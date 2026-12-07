import * as cp from "node:child_process";
import * as crypto from "node:crypto";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import * as process from "node:process";

/**
 * Fetches the SDKs the native features build against into `.sdks/`, where `.cargo/config.toml` points the builds. Each
 * is pinned to a commit and checked out sparsely, only the headers and libraries a build reads. Pinned archives add
 * Steam Audio wherever Valve builds it, Jolt on Windows and on Apple silicon, and libclang, DXC and SDL3 on Windows;
 * elsewhere `.sdks/libclang` links the system's one and SDL is the system's. What a target gets is listed under its
 * key, so a new target is a new key beside the others and one with no key is fetched nothing.
 */
const REPOSITORY_ROOT = path.resolve(import.meta.dirname, "..", "..");
const SDKS_ROOT = path.join(REPOSITORY_ROOT, ".sdks");

/**
 * The target the SDKs are fetched for, as its key in the tables below (`win32-x64`, `darwin-arm64`): the host's own,
 * as every build here is native. A library is one architecture's, so the platform alone does not name it.
 */
const TARGET = `${process.platform}-${process.arch}`;

/**
 * @typedef {object} ISdk
 * @property {string} name - its directory under `.sdks/`
 * @property {string} repository - where it is fetched from
 * @property {string} commit - the commit it is pinned to
 * @property {Record<string, ReadonlyArray<string>>} paths - what is checked out, on every target (`common`) and on
 *   each one by its key
 */

/** @type {ReadonlyArray<ISdk>} */
const SDKS = [
  {
    // DLSS 310.9.16: the NGX headers, the static libraries the `dlss` feature links, and the runtime libraries a build
    // places beside its executable: super resolution's and ray reconstruction's.
    name: "dlss",
    repository: "https://github.com/NVIDIA/DLSS.git",
    commit: "9981c6350dc58c0ce21f024fd65e31e851c31689",
    paths: {
      common: ["/include/", "/LICENSE.txt"],
      "win32-x64": [
        "/lib/Windows_x86_64/x64/nvsdk_ngx_d.lib",
        "/lib/Windows_x86_64/x64/nvsdk_ngx_s.lib",
        "/lib/Windows_x86_64/rel/nvngx_dlss.dll",
        "/lib/Windows_x86_64/rel/nvngx_dlssd.dll",
      ],
      "linux-x64": [
        "/lib/Linux_x86_64/libnvsdk_ngx.a",
        "/lib/Linux_x86_64/rel/libnvidia-ngx-dlss.so.310.9.16",
        "/lib/Linux_x86_64/rel/libnvidia-ngx-dlssd.so.310.9.16",
      ],
    },
  },
  {
    // NVAPI's headers, which the renderer's Reflex bindings are written against and checked by: the struct layouts,
    // their version words and the interface ids `nvapi64.dll`, installed with NVIDIA's driver, answers. No library is
    // linked or shipped.
    name: "nvapi",
    repository: "https://github.com/NVIDIA/nvapi.git",
    commit: "51e5aae4bc40c3ccd3fb7d4dfd94256e7bfc496e",
    paths: { common: ["/*.h", "/License.txt", "/LICENSE*"] },
  },
  {
    // Vulkan's C headers 1.4.365, which the NGX headers include: what of the Vulkan SDK the `dlss` feature needs.
    name: "vulkan-headers",
    repository: "https://github.com/KhronosGroup/Vulkan-Headers.git",
    commit: "c46850864f4661461b0f6cb9922c058ffea4915e",
    paths: { common: ["/include/vulkan/*.h", "/include/vk_video/", "/LICENSE.md"] },
  },
];

/**
 * @param {string} dir - a repository
 * @param {ReadonlyArray<string>} args - git's arguments
 * @returns {string} what git printed, trimmed
 */
function git(dir, args) {
  return cp
    .execFileSync("git", ["-C", dir, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] })
    .trim();
}

/**
 * @param {string} dir - a repository
 * @returns {string | null} the commit checked out, or null where none is
 */
function readHead(dir) {
  try {
    return cp
      .execFileSync("git", ["-C", dir, "rev-parse", "HEAD"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] })
      .trim();
  } catch {
    return null;
  }
}

/**
 * Checks an SDK out at its commit, fetching only the blobs its paths need; one already there is left as it is, and one
 * at another commit is fetched afresh, so no older commit's files ride along in a cache saved from it.
 *
 * @param {ISdk} sdk - the SDK
 */
function fetchSdk(sdk) {
  const dir = path.join(SDKS_ROOT, sdk.name);
  const patterns = [...sdk.paths.common, ...(sdk.paths[TARGET] ?? [])];
  const head = readHead(dir);

  if (head !== null && head !== sdk.commit) {
    console.info(`${sdk.name} moves from ${head.slice(0, 12)}, so it is fetched afresh`);
    fs.rmSync(dir, { recursive: true, force: true });
  }

  fs.mkdirSync(dir, { recursive: true });

  if (!fs.existsSync(path.join(dir, ".git"))) {
    git(dir, ["init", "--quiet"]);
    git(dir, ["remote", "add", "origin", sdk.repository]);
  }

  git(dir, ["remote", "set-url", "origin", sdk.repository]);
  git(dir, ["sparse-checkout", "set", "--no-cone", ...patterns]);

  if (readHead(dir) !== sdk.commit) {
    console.info(`Fetching ${sdk.name} at ${sdk.commit.slice(0, 12)} from ${sdk.repository}`);
    git(dir, ["fetch", "--quiet", "--depth", "1", "--filter=blob:none", "origin", sdk.commit]);
    git(dir, ["checkout", "--quiet", "--detach", sdk.commit]);
  }

  if (readHead(dir) !== sdk.commit) {
    throw new Error(`${sdk.name} is not at ${sdk.commit} in ${dir}`);
  }

  console.info(`${sdk.name}: ${path.relative(REPOSITORY_ROOT, dir)} at ${sdk.commit.slice(0, 12)}`);
}

/**
 * @typedef {object} IArchivedFile
 * @property {string} member - where the archive holds it
 * @property {string} file - its name under the tool's directory
 * @property {string} hash - its pinned SHA-256
 */

/**
 * @typedef {object} IDownloadedFile
 * @property {string} url - where it is downloaded from as it is
 * @property {string} file - its name under the tool's directory
 * @property {string} hash - its pinned SHA-256
 */

/**
 * @typedef {object} IArchive
 * @property {string} url - where it is downloaded from
 * @property {string} hash - its pinned SHA-256
 * @property {Partial<Record<string, ReadonlyArray<IArchivedFile>>>} files - what is taken out of it for each target, by
 *   the target's key
 */

/**
 * @typedef {object} IArchivedTool
 * @property {string} name - its directory under `.sdks/`, which is this tool's alone
 * @property {ReadonlyArray<IArchive>} archives - where its files come from: one archive holding several targets' files,
 *   or one for each target; a target is in one archive at most, and a tool with none for the target is not fetched
 * @property {ReadonlyArray<IDownloadedFile>} [downloads] - files fetched beside the archive's on every target it is
 */

/**
 * Steam Audio's files for macOS, whose library holds both architectures.
 *
 * @type {ReadonlyArray<IArchivedFile>}
 */
const STEAM_AUDIO_MACOS_FILES = [
  {
    member: "steamaudio/lib/osx/libphonon.dylib",
    file: "libphonon.dylib",
    hash: "7cedf26c7e1fdb378971989236c52af6723246226381f14da855a028f142f92c",
  },
  {
    member: "steamaudio/THIRDPARTY.md",
    file: "THIRDPARTY.md",
    hash: "a95e143e7d2466e82a28d6680c7287d9fc7d772136c323ab538a6d24472e70f0",
  },
];

/**
 * One of `oxijolt-sys`'s release archives, which holds one target's files under a directory of its own name: the
 * static libraries with the debug renderer, the headers, the manifest its build script checks against its features,
 * and the licences.
 *
 * @param {string} name - the archive's name, without its extension
 * @param {string} hash - the archive's pinned SHA-256, as the crate's `prebuilt.txt` lists it
 * @param {string} target - the target it is built for, by its key
 * @param {ReadonlyArray<[string, string]>} files - each file's path in the archive's directory and its pinned SHA-256
 * @returns {IArchive} the archive
 */
function createJoltArchive(name, hash, target, files) {
  return {
    url: `https://github.com/pockerhead/oxijolt/releases/download/v1.6.0/${name}.tar.gz`,
    hash,
    files: { [target]: files.map(([file, fileHash]) => ({ member: `${name}/${file}`, file, hash: fileHash })) },
  };
}

/** @type {ReadonlyArray<IArchivedTool>} */
const ARCHIVED_TOOLS = [
  {
    // libclang for Windows as LLVM builds it, from its Python package: bindgen loads it to generate the NGX and Steam
    // Audio bindings, and `.cargo/config.toml` points `LIBCLANG_PATH` at it, so no LLVM install is needed.
    name: "libclang",
    archives: [
      {
        url:
          "https://files.pythonhosted.org/packages/0b/2d/3f480b1e1d31eb3d6de5e3ef641954e5c67430d5ac93b7fa7e07589576c7/" +
          "libclang-18.1.1-py2.py3-none-win_amd64.whl",
        hash: "4dd2d3b82fab35e2bf9ca717d7b63ac990a3519c7e312f19fa8e86dcc712f7fb",
        files: {
          "win32-x64": [
            {
              member: "libclang-18.1.1.data/platlib/clang/native/libclang.dll",
              file: "libclang.dll",
              hash: "b13ec96d9a036d6c6c36dd09e00415ead7acc7fcfd40e721bf33ea86b3490f9d",
            },
          ],
        },
      },
    ],
  },
  {
    // DXC 1.9.2609 (September 2026), which the renderer's D3D12 compiles shader model 6 with, ray queries among it; the
    // application ships it beside its executable, as `bin/xrf-editor/tauri.windows.conf.json` maps it, with its
    // licences.
    name: "dxc",
    archives: [
      {
        url: "https://github.com/microsoft/DirectXShaderCompiler/releases/download/v1.9.2609/dxc_2026_09_29.zip",
        hash: "ad31b1fc8443175d204f77a611fdb3ef2ec42759bdc2f1167368de24a4a7e7f1",
        files: {
          "win32-x64": [
            {
              member: "bin/x64/dxcompiler.dll",
              file: "dxcompiler.dll",
              hash: "0689e2fee0a1c9df8662a59680469f24e2a3ad7ce6bbbcc9284f7a83172bfc59",
            },
            {
              member: "LICENCE-MIT.txt",
              file: "LICENCE-MIT.txt",
              hash: "903df5512f7d02609fed0c780a9b704f5a3eeb6e4d84ebe42a29845c81899a3c",
            },
            {
              member: "LICENSE-LLVM.txt",
              file: "LICENSE-LLVM.txt",
              hash: "729615317e28dd03907e46f0fc3b5e88f7853cee61d1a1471d2749335516b46f",
            },
            {
              member: "LICENSE-MS.txt",
              file: "LICENSE-MS.txt",
              hash: "734f72f239fe7b07b4c7203f294c1a7ce27095687278bab7e56d630d7c672963",
            },
          ],
        },
      },
    ],
  },
  {
    // Steam Audio 4.8.1 (February 2026), the audio's acoustics: `audionimbus-sys` links the library (`STEAMAUDIO_LIB_DIR`
    // in `.cargo/config.toml`), and the application ships it with Valve's licence and its third-party notices, as
    // `bin/xrf-editor/tauri.windows.conf.json` and `tauri.macos.conf.json` map them.
    name: "steam-audio",
    archives: [
      {
        url: "https://github.com/ValveSoftware/steam-audio/releases/download/v4.8.1/steamaudio_4.8.1.zip",
        hash: "4a0aa5ec1176f38f0b0993a37c2259d9e86f27e22d5e24f83ec4c3cb9a1d5449",
        files: {
          "win32-x64": [
            {
              member: "steamaudio/lib/windows-x64/phonon.dll",
              file: "phonon.dll",
              hash: "ca3dbc01dbc24492717011e80f6a51404ca143ae344ca660971d2c983f1e058d",
            },
            {
              member: "steamaudio/lib/windows-x64/phonon.lib",
              file: "phonon.lib",
              hash: "b6b2dc8c5f91b4d7ae8d9eef03203df8d4675f1f8816fb7ac1b7a6ee3eb0f4d8",
            },
            {
              member: "steamaudio/THIRDPARTY.md",
              file: "THIRDPARTY.md",
              hash: "a95e143e7d2466e82a28d6680c7287d9fc7d772136c323ab538a6d24472e70f0",
            },
          ],
          "darwin-arm64": STEAM_AUDIO_MACOS_FILES,
          "darwin-x64": STEAM_AUDIO_MACOS_FILES,
          "linux-x64": [
            {
              member: "steamaudio/lib/linux-x64/libphonon.so",
              file: "libphonon.so",
              hash: "faf7c4d69e0f104366f6553cda38d3f946f761f7db223baf12663f6fbf2387da",
            },
            {
              member: "steamaudio/THIRDPARTY.md",
              file: "THIRDPARTY.md",
              hash: "a95e143e7d2466e82a28d6680c7287d9fc7d772136c323ab538a6d24472e70f0",
            },
          ],
        },
      },
    ],
    downloads: [
      {
        url: "https://raw.githubusercontent.com/ValveSoftware/steam-audio/0da18255cca520771f363ee01f100572b39a308e/LICENSE.md",
        file: "LICENSE.md",
        hash: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
      },
    ],
  },
  {
    // SDL 3.4.20 (November 2026), the game's window and input, as SDL builds it for Visual C++, so no C build is
    // needed. It moves in step with `sdl3-sys`, whose 0.7.3 targets this release. A crate linking it finds `SDL3.lib`
    // through `SDL3_LIB_DIR` (`.cargo/config.toml`), and its binary needs `SDL3.dll` at run time. Windows only:
    // elsewhere the game links the system's SDL.
    name: "sdl3",
    archives: [
      {
        url: "https://github.com/libsdl-org/SDL/releases/download/release-3.4.20/SDL3-devel-3.4.20-VC.zip",
        hash: "1ec3009655ee37b1f73e52b3b120acc5afd8abaf9532f3303b1bf1dfe91b5969",
        files: {
          "win32-x64": [
            {
              member: "SDL3-3.4.20/lib/x64/SDL3.dll",
              file: "SDL3.dll",
              hash: "66844f10251cc1c10619ed5d8e4e3224f564900ee6d69ba87d63de782addae40",
            },
            {
              member: "SDL3-3.4.20/lib/x64/SDL3.lib",
              file: "SDL3.lib",
              hash: "c60802d826fe9a724f824ecdeac1f422bdf53a53705ef32eb12dd73e5d566e2c",
            },
            {
              member: "SDL3-3.4.20/LICENSE.txt",
              file: "LICENSE.txt",
              hash: "1c040b8271b37e5076359f8fd54240e371114112924d2df81ef87c7d6a1dfdfd",
            },
          ],
        },
      },
    ],
  },
  {
    // Jolt Physics 5.6.0 through joltc, as `oxijolt-sys` 1.6.0's release builds them, an archive for each target (its
    // prebuilt list, `prebuilt.txt`, pins their hashes). `JOLTC_LIB_DIR` (`.cargo/config.toml`) points the build here,
    // so it neither downloads nor runs CMake, and refuses to build where nothing is fetched. The Visual C++ one is
    // built with AVX2 and FMA, so it needs a CPU with them. They move in step with `oxijolt`'s version in
    // `crates/xrf-physics`.
    name: "jolt",
    archives: [
      createJoltArchive(
        "oxijolt-sys-1.6.0-x86_64-pc-windows-msvc-debug-renderer",
        "a44f7421a7540a0ff8464ed8ca91e695006ae761b006ea0da2fcb00abf23d7c2",
        "win32-x64",
        [
          ["lib/Jolt.lib", "824ac6a9f759f0b09676baff733fb758461cc585044bc234cb82f9241b9d279b"],
          ["lib/joltc.lib", "70bc9f329904f7215a87d03a961eb7823bc0cbafa99ab74d5f7f68111447b9ee"],
          ["include/joltc.h", "c96b072e1c5f1baa40658a70ac604468525ba2adb79a33b926f948bcaebe1db9"],
          ["include/joltc_ext.h", "ff01db494338e8c658ec06e8ec4fd4928ea36c4dde799295a0a5d4ee6ab477ec"],
          ["oxijolt-sys-manifest.txt", "e38a58a89488c2c7aa66aff15bc542489ee25a3540ba00da4cbffd8e07deae37"],
          ["PROVENANCE.txt", "cb3defbd29bbf3daac071c9ba9d2b95e74197821f4879b61dddf958861c65ac6"],
          ["LICENSE-MIT", "99c484fc2089a910258d328ce3081fd8801252d1a31562b72713b9c8dcc290df"],
          ["LICENSE-APACHE", "e03ba41d7fab20700769fe4118bab50d800cb74f990353a05d2f5fff1c228363"],
          ["licenses/joltc-LICENSE", "34feedb17b9792e6044c302c60fe9d9394f2b5a49f535c77f72f401e8f4c93e3"],
          ["licenses/JoltPhysics-LICENSE", "8d1c7e0303333dfdafcc6583c620eb163e9c6c53c7cebcb53db78eaa9807e76c"],
        ]
      ),
      createJoltArchive(
        "oxijolt-sys-1.6.0-aarch64-apple-darwin-debug-renderer",
        "d03be3a14ec831106ef9539f4921397055e4f16195f699a78f0e7ff96b47e1c5",
        "darwin-arm64",
        [
          ["lib/libJolt.a", "d88798e443562d4d66f9b34f614095b77b590c59c3aeb0290aa10455c7f78521"],
          ["lib/libjoltc.a", "19e1928f1195b738f4cd51d917836a19016840fbaa53bf4278744d688d2dba69"],
          ["include/joltc.h", "5b6e2ca74170bb0c7760463e965f9958691a15bbf7b80ffd005886c9895759a7"],
          ["include/joltc_ext.h", "c82736fad45f921e5fb7dfc70b44852a375476d04348add29f25af8a207b0a38"],
          ["oxijolt-sys-manifest.txt", "6ce7628c06926623c60d738af2a49d6d9a7d7cd45f80e8e911e1f6f3f6f4ba54"],
          ["PROVENANCE.txt", "e80dbbdcc4f2424bd4d8438b9f2250386d32c4ba38bc72427a82cf21ff510007"],
          ["LICENSE-MIT", "f36989bfe584863fa00d5ca49306d40af070f49903c9b55d5fc2f7a5b9ca746a"],
          ["LICENSE-APACHE", "b40930bbcf80744c86c46a12bc9da056641d722716c378f5659b9e555ef833e1"],
          ["licenses/joltc-LICENSE", "afdd2e799fae375a71ce7ff6addb35b77f064c19321593aa869a662c2dc213b1"],
          ["licenses/JoltPhysics-LICENSE", "800abe35d64ad9defd636ff1ee8c961e06f0ebca3ef8d10083e8aa0e8ef86ac3"],
        ]
      ),
    ],
  },
];

/**
 * @param {Buffer | string} data - bytes, or a file's path
 * @returns {string} their SHA-256, in hex
 */
function hash(data) {
  return crypto
    .createHash("sha256")
    .update(typeof data === "string" ? fs.readFileSync(data) : data)
    .digest("hex");
}

/**
 * @param {string} url - what to download
 * @param {string} what - what it is, for an error
 * @returns {Promise<Buffer>} its bytes
 */
async function download(url, what) {
  const response = await fetch(url);

  if (!response.ok) {
    throw new Error(`${what} is not fetched: ${response.status} ${response.statusText}`);
  }

  return Buffer.from(await response.arrayBuffer());
}

/**
 * Takes `members` out of `archive`, a gzipped tarball or a zip (a wheel is one), into `into`. Windows' own tar and
 * macOS's bsdtar read both; on Linux GNU tar reads the tarball and unzip the zip, which GNU tar cannot.
 *
 * @param {string} archive - the archive, named with its extension
 * @param {string} into - the directory the members land in, by their paths
 * @param {ReadonlyArray<string>} members - what to take out
 */
function extract(archive, into, members) {
  if (process.platform !== "linux" || archive.endsWith(".tar.gz")) {
    const tar =
      process.platform === "win32"
        ? path.join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe")
        : process.platform === "darwin"
          ? "/usr/bin/tar"
          : "tar";

    cp.execFileSync(tar, ["-xf", archive, "-C", into, ...members]);

    return;
  }

  try {
    cp.execFileSync("unzip", ["-q", "-o", archive, ...members, "-d", into]);
  } catch (error) {
    if (error.code === "ENOENT") {
      throw new Error("unzip is not installed: install it (the `unzip` package) to fetch the SDKs' archives", {
        cause: error,
      });
    }

    throw error;
  }
}

/**
 * Places a tool's files for the target in `.sdks/<name>/`, downloading its archive only where a file there is
 * missing or not the pinned one; a tool with no archive for the target is left alone.
 *
 * @param {IArchivedTool} tool - the tool
 */
async function fetchArchived(tool) {
  const dir = path.join(SDKS_ROOT, tool.name);
  const archive = tool.archives.find((it) => it.files[TARGET] !== undefined);

  if (archive === undefined) {
    return;
  }

  const files = archive.files[TARGET];
  const downloads = tool.downloads ?? [];

  function isPlaced(file) {
    return fs.existsSync(path.join(dir, file.file)) && hash(path.join(dir, file.file)) === file.hash;
  }

  const isArchiveCurrent = files.every(isPlaced);
  const staleDownloads = downloads.filter((it) => !isPlaced(it));
  const isUpToDate = isArchiveCurrent && staleDownloads.length === 0;

  if (!isArchiveCurrent) {
    console.info(`Fetching ${tool.name} from ${archive.url}`);

    const bytes = await download(archive.url, `${tool.name}'s archive`);

    if (hash(bytes) !== archive.hash) {
      throw new Error(`${tool.name}'s archive is not the pinned one`);
    }

    const scratch = fs.mkdtempSync(path.join(os.tmpdir(), `xrf-${tool.name}-`));

    try {
      const packed = path.join(scratch, path.basename(new URL(archive.url).pathname));

      fs.writeFileSync(packed, bytes);
      extract(
        packed,
        scratch,
        files.map((file) => file.member)
      );
      for (const file of files) {
        fs.mkdirSync(path.dirname(path.join(dir, file.file)), { recursive: true });
        fs.copyFileSync(path.join(scratch, file.member), path.join(dir, file.file));
      }
    } finally {
      fs.rmSync(scratch, { recursive: true, force: true });
    }
  }

  for (const file of staleDownloads) {
    console.info(`Fetching ${tool.name}'s ${file.file} from ${file.url}`);
    fs.mkdirSync(dir, { recursive: true });
    fs.writeFileSync(path.join(dir, file.file), await download(file.url, `${tool.name}'s ${file.file}`));
  }

  // What was just written is checked against its pin; what was already in place passed that check above.
  for (const file of [...(isArchiveCurrent ? [] : files), ...staleDownloads]) {
    if (!isPlaced(file)) {
      throw new Error(`${tool.name}'s ${file.file} is not the pinned one`);
    }
  }

  console.info(`${tool.name}: ${path.relative(REPOSITORY_ROOT, dir)}${isUpToDate ? ", up to date" : ""}`);
}

/**
 * The system's libclang, which bindgen loads to generate the NGX and Steam Audio bindings where no libclang is fetched.
 *
 * @returns {string | null} the library's path, or null where none is installed
 */
function findSystemLibclang() {
  const versioned = fs.existsSync("/usr/lib")
    ? fs
        .readdirSync("/usr/lib")
        .filter((name) => name.startsWith("llvm-"))
        .map((name) => path.join("/usr/lib", name, "lib"))
    : [];
  const xcode = readCommand("xcode-select", ["--print-path"]);
  const candidates = [
    readCommand("llvm-config", ["--libdir"]),
    xcode && path.join(xcode, "usr", "lib"),
    xcode && path.join(xcode, "Toolchains", "XcodeDefault.xctoolchain", "usr", "lib"),
    "/Library/Developer/CommandLineTools/usr/lib",
    "/opt/homebrew/opt/llvm/lib",
    "/usr/local/opt/llvm/lib",
    "/usr/lib",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/local/lib",
    ...versioned,
  ].filter(Boolean);
  // Debian and Ubuntu install a versioned library, `libclang-<n>.so` or `libclang.so.<n>`, which clang-sys finds too.
  const pattern = /^libclang(-[\d.]+)?\.(so(\.[\d.]+)?|dylib)$/;

  for (const dir of candidates) {
    const name = fs.existsSync(dir) ? fs.readdirSync(dir).find((it) => pattern.test(it)) : undefined;

    if (name) {
      return path.join(dir, name);
    }
  }

  return null;
}

/**
 * Links the system's libclang into `.sdks/libclang`, where `.cargo/config.toml` points `LIBCLANG_PATH` on every
 * platform; one set in the environment wins over both. A link already there to the same library is left alone.
 */
function linkSystemLibclang() {
  const dir = path.join(SDKS_ROOT, "libclang");
  const library = findSystemLibclang();

  if (library === null) {
    console.warn(
      "libclang is not found: building xrf-tools needs it installed (Xcode's command line tools, libclang-dev or " +
        "LLVM), or LIBCLANG_PATH set to the directory holding it."
    );

    return;
  }

  const link = path.join(dir, path.basename(library));

  if (readLink(link) === library && fs.readdirSync(dir).length === 1) {
    console.info(`libclang: ${path.relative(REPOSITORY_ROOT, link)} -> ${library}, up to date`);

    return;
  }

  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  fs.symlinkSync(library, link);
  console.info(`libclang: ${path.relative(REPOSITORY_ROOT, link)} -> ${library}`);
}

/**
 * @param {string} link - a path
 * @returns {string | null} what the symbolic link there points at, or null where none is
 */
function readLink(link) {
  try {
    return fs.readlinkSync(link);
  } catch {
    return null;
  }
}

/**
 * @param {string} command - a command
 * @param {ReadonlyArray<string>} args - its arguments
 * @returns {string | null} what it printed, trimmed, or null where it is not installed or fails
 */
function readCommand(command, args) {
  try {
    return cp.execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch {
    return null;
  }
}

for (const sdk of SDKS) {
  fetchSdk(sdk);
}

for (const tool of ARCHIVED_TOOLS) {
  await fetchArchived(tool);
}

if (process.platform !== "win32") {
  linkSystemLibclang();
}
