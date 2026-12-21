/**
 * Tells which units of a build directory no build takes any more. It needs no build to tell: every unit's fingerprint
 * names the exact units it was built against, so when one was last used follows from those built on it.
 */

/**
 * @typedef {import("./units.mjs").IUnit} IUnit
 */

/**
 * @typedef {object} ILockedPackages
 * @property {ReadonlySet<string>} names - every locked package's name
 * @property {ReadonlySet<string>} releases - every locked package, as `<name>-<version>`
 * @property {ReadonlyArray<string>} commits - the commits Git packages are locked to
 */

/**
 * @param {string} lockfile - a `Cargo.lock`'s text
 * @returns {ILockedPackages} the packages it locks
 */
export function parseLockfile(lockfile) {
  const names = new Set();
  const releases = new Set();
  const commits = new Set();

  for (const entry of lockfile.split("[[package]]").slice(1)) {
    const name = /^name = "(.+)"$/m.exec(entry)?.[1];
    const version = /^version = "(.+)"$/m.exec(entry)?.[1];
    const commit = /^source = "git\+.*#([0-9a-f]+)"$/m.exec(entry)?.[1];

    names.add(name);
    releases.add(`${name}-${version}`);

    if (commit !== undefined) {
      commits.add(commit);
    }
  }

  return { names, releases, commits: [...commits] };
}

/**
 * Finds the stale units: those compiled from a package `Cargo.lock` no longer holds, those a later copy of the same
 * variant replaced, those not used since `usedSince`, and those built against any of these, which Cargo would build
 * anew.
 *
 * @param {ReadonlyArray<IUnit>} units - a build directory's units
 * @param {ILockedPackages} locked - the packages builds take now
 * @param {number} usedSince - when a unit must have been used last to stay, in milliseconds
 * @returns {Set<IUnit>} the stale ones
 */
export function findStaleUnits(units, locked, usedSince) {
  const graph = createUnitGraph(units);
  const stale = new Set(
    units.filter((unit) => !isLocked(unit, locked) || graph.usedAt.get(unit) < usedSince || isReplaced(unit, graph))
  );
  const pending = [...stale];

  while (pending.length > 0) {
    for (const dependent of graph.dependents.get(pending.pop())) {
      if (!stale.has(dependent)) {
        stale.add(dependent);
        pending.push(dependent);
      }
    }
  }

  return stale;
}

/**
 * @typedef {object} IUnitGraph
 * @property {ReadonlyMap<IUnit, ReadonlyArray<IUnit>>} dependents - the units built against each
 * @property {ReadonlyMap<IUnit, number>} usedAt - when each was last built or built against, in milliseconds
 * @property {ReadonlyMap<string, ReadonlyArray<IUnit>>} copies - the units building the same thing, by what that is
 * @property {(unit: IUnit) => ReadonlyMap<string, ReadonlySet<string>>} getFeatures - the features of every crate a
 *   unit reaches, its own among them
 */

/**
 * @param {ReadonlyArray<IUnit>} units - a build directory's units
 * @returns {IUnitGraph} how they were built against one another
 */
function createUnitGraph(units) {
  const byHash = new Map(units.filter((unit) => unit.hash !== "").map((unit) => [unit.hash, unit]));
  const dependencies = new Map(
    units.map((unit) => [unit, unit.dependencies.map((hash) => byHash.get(hash)).filter((it) => it !== undefined)])
  );
  const dependents = new Map(units.map((unit) => [unit, []]));

  for (const [unit, built] of dependencies) {
    for (const dependency of built) {
      dependents.get(dependency).push(unit);
    }
  }

  const usedAt = new Map();

  function getUsedAt(unit) {
    if (!usedAt.has(unit)) {
      usedAt.set(unit, Math.max(unit.builtAt, ...dependents.get(unit).map(getUsedAt)));
    }

    return usedAt.get(unit);
  }

  units.forEach(getUsedAt);

  const features = new Map();

  function getFeatures(unit) {
    if (!features.has(unit)) {
      const reached = new Map();

      for (const from of dependencies.get(unit).map(getFeatures)) {
        for (const [crate, sets] of from) {
          reached.set(crate, reached.has(crate) ? reached.get(crate).union(sets) : sets);
        }
      }

      const own = getCopyKey(unit);

      features.set(unit, reached.set(own, new Set([...(reached.get(own) ?? []), unit.features])));
    }

    return features.get(unit);
  }

  return { dependents, usedAt, copies: Map.groupBy(units, getCopyKey), getFeatures };
}

/**
 * @param {IUnit} unit - a unit
 * @returns {string} what it builds and how, but for its features and what it is built against
 */
function getCopyKey(unit) {
  return JSON.stringify([unit.package, unit.target, unit.variant, unit.source]);
}

/**
 * @param {IUnit} unit - a unit
 * @param {ILockedPackages} locked - the packages builds take now
 * @returns {boolean} whether the package it is compiled from is among them; one that does not tell is taken to be
 */
function isLocked(unit, locked) {
  return (
    locked.names.has(unit.package) &&
    (!unit.source ||
      locked.releases.has(unit.source) ||
      locked.commits.some((commit) => commit.startsWith(unit.source)))
  );
}

/**
 * Whether a later copy took a unit's place. Selecting other packages builds a crate with other features somewhere
 * beneath it, and both copies stay in use, so a copy replaces only one that agrees with it on the features of every
 * crate both reach: what is left to tell them apart is a dependency added, dropped or moved.
 *
 * @param {IUnit} unit - a unit
 * @param {IUnitGraph} graph - the units it is among
 * @returns {boolean} whether one of them replaced it
 */
function isReplaced(unit, graph) {
  // A build script's run names no source, and goes with the script it ran.
  if (unit.source === null) {
    return false;
  }

  return graph.copies
    .get(getCopyKey(unit))
    .some(
      (copy) =>
        copy.hash !== "" &&
        copy.features === unit.features &&
        graph.usedAt.get(copy) > graph.usedAt.get(unit) &&
        areFeaturesAlike(graph.getFeatures(copy), graph.getFeatures(unit))
    );
}

/**
 * @param {ReadonlyMap<string, ReadonlySet<string>>} left - the features of the crates one unit reaches
 * @param {ReadonlyMap<string, ReadonlySet<string>>} right - those of another's
 * @returns {boolean} whether every crate both reach has the same features in both
 */
function areFeaturesAlike(left, right) {
  return [...left].every(([crate, features]) => {
    const others = right.get(crate);

    return others === undefined || features.symmetricDifference(others).size === 0;
  });
}
