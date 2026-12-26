/**
 * Finds the units of a build directory that no build uses any more, without running a build.
 *
 * A unit's fingerprint names the exact units it was built against, so its last use follows from the units built on it.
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
 * Finds the stale units, and every unit built against one, which Cargo would build anew.
 *
 * A unit is stale when `Cargo.lock` no longer holds its package, when a later copy of the same variant replaced it, or
 * when it was not used since `usedSince`.
 *
 * @param {ReadonlyArray<IUnit>} units - a build directory's units
 * @param {ILockedPackages} locked - the packages `Cargo.lock` holds
 * @param {number} usedSince - earliest use time that keeps a unit, in milliseconds
 * @returns {Set<IUnit>} the stale units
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
 * @property {ReadonlyMap<IUnit, ReadonlyArray<IUnit>>} dependents - units built against each unit
 * @property {ReadonlyMap<IUnit, number>} usedAt - time each unit was last built or built against, in milliseconds
 * @property {ReadonlyMap<string, ReadonlyArray<IUnit>>} copies - units that build the same thing, by `getCopyKey`
 * @property {(unit: IUnit) => ReadonlyMap<string, ReadonlySet<string>>} getFeatures - features of every crate a unit
 *   reaches, its own included
 */

/**
 * Links units to those they were built against.
 *
 * @param {ReadonlyArray<IUnit>} units - a build directory's units
 * @returns {IUnitGraph} the graph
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
 * @returns {string} key of what it builds and how, without its features and dependencies
 */
function getCopyKey(unit) {
  return JSON.stringify([unit.package, unit.target, unit.variant, unit.source]);
}

/**
 * @param {IUnit} unit - a unit
 * @param {ILockedPackages} locked - the packages `Cargo.lock` holds
 * @returns {boolean} whether its package is among them, checked by name alone when it has no registry or Git source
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
 * Returns whether a later copy replaced a unit.
 *
 * Building another selection of packages can build a crate against dependencies with other features, and both copies
 * stay in use. A copy therefore replaces only a unit that has the same features in every crate both reach. The two then
 * differ only by a dependency that was added, dropped or moved.
 *
 * @param {IUnit} unit - a unit
 * @param {IUnitGraph} graph - graph of the units it is among
 * @returns {boolean} whether one of them replaced it
 */
function isReplaced(unit, graph) {
  // The run of a build script has no source, and is removed with the script it ran.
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
 * @param {ReadonlyMap<string, ReadonlySet<string>>} left - features of the crates one unit reaches
 * @param {ReadonlyMap<string, ReadonlySet<string>>} right - features of the crates another unit reaches
 * @returns {boolean} whether every crate that both reach has the same features in both
 */
function areFeaturesAlike(left, right) {
  return [...left].every(([crate, features]) => {
    const others = right.get(crate);

    return others === undefined || features.symmetricDifference(others).size === 0;
  });
}
