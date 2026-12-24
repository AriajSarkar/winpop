import { mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";

const ROOT = resolve(import.meta.dir, "..");
const DEFAULT_CONF = join(ROOT, "apps/winpop-taskmgr/src-tauri/tauri.conf.json");

export interface UpdaterManifestPlatform {
  signature: string;
  url: string;
}

export interface UpdaterManifest {
  version: string;
  notes: string;
  pub_date: string;
  platforms: Record<string, UpdaterManifestPlatform>;
}

function readArgs(argv: string[]): Map<string, string> {
  const args = new Map<string, string>();
  for (let i = 0; i < argv.length; i += 2) {
    const key = argv[i];
    const value = argv[i + 1];
    if (!key?.startsWith("--") || !value) {
      throw new Error(`Invalid argument near ${key ?? "(end)"}`);
    }
    args.set(key.slice(2), value);
  }
  return args;
}

function collectFiles(dir: string): string[] {
  const entries: string[] = [];
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    if (statSync(full).isDirectory()) {
      entries.push(...collectFiles(full));
    } else {
      entries.push(full);
    }
  }
  return entries.sort();
}

export function detectArtifact(
  filePath: string,
): { os: "linux" | "windows" | "darwin"; installer: string } | null {
  const normalized = filePath.replaceAll("\\", "/").toLowerCase();
  const fileName = basename(filePath).toLowerCase();

  if (fileName.endsWith(".sig") || fileName.endsWith(".dmg") || fileName.endsWith(".apk")) {
    return null;
  }
  if (fileName.endsWith(".appimage")) return { os: "linux", installer: "appimage" };
  if (fileName.endsWith(".deb")) return { os: "linux", installer: "deb" };
  if (fileName.endsWith(".app.tar.gz")) return { os: "darwin", installer: "app" };
  if (fileName.endsWith(".exe") || normalized.includes("/bundle/nsis/")) {
    return { os: "windows", installer: "nsis" };
  }
  if (fileName.endsWith(".msi")) return { os: "windows", installer: "msi" };
  return null;
}

export function detectArch(filePath: string, os: "linux" | "windows" | "darwin"): string {
  const normalized = filePath.replaceAll("\\", "/").toLowerCase();
  const fileName = basename(filePath).toLowerCase();
  if (normalized.includes("aarch64") || normalized.includes("arm64")) return "aarch64";
  if (normalized.includes("x86_64") || normalized.includes("x64") || fileName.includes("_amd64.deb")) {
    return "x86_64";
  }
  if (fileName.includes("_i386.deb") || normalized.includes("i686")) return "i686";
  return os === "darwin" ? "aarch64" : "x86_64";
}

export function normalizeReleaseTag(rawTag: string): string {
  return /^(?:[a-z0-9-]+-)?v/.test(rawTag) ? rawTag : `v${rawTag}`;
}

function encodeReleaseAsset(fileName: string): string {
  return encodeURIComponent(fileName).replaceAll("%20", "+");
}

export function createManifest(params: {
  artifactRoot: string;
  repo: string;
  tag: string;
  version: string;
  notes?: string;
}): UpdaterManifest {
  const files = collectFiles(params.artifactRoot);
  const fileSet = new Set(files);
  const platforms: Record<string, UpdaterManifestPlatform> = {};

  for (const file of files) {
    const artifact = detectArtifact(file);
    if (!artifact) continue;
    const signaturePath = `${file}.sig`;
    if (!fileSet.has(signaturePath)) continue;

    const signature = readFileSync(signaturePath, "utf8").trim();
    if (!signature) {
      throw new Error(`Empty signature file: ${signaturePath}`);
    }

    const arch = detectArch(file, artifact.os);
    const target = `${artifact.os}-${arch}-${artifact.installer}`;
    const fileName = basename(file);
    platforms[target] = {
      signature,
      url: `https://github.com/${params.repo}/releases/download/${params.tag}/${encodeReleaseAsset(fileName)}`,
    };
  }

  if (Object.keys(platforms).length === 0) {
    throw new Error(`No signed updater artifacts found under ${params.artifactRoot}`);
  }

  return {
    version: params.version,
    notes: params.notes ?? `See the GitHub release notes for ${params.tag}.`,
    pub_date: new Date().toISOString(),
    platforms,
  };
}

function main(): void {
  const args = readArgs(process.argv.slice(2));
  const conf = JSON.parse(readFileSync(DEFAULT_CONF, "utf8")) as { version: string };
  const artifactRoot = resolve(ROOT, args.get("artifacts") ?? "out/release/bundles");
  const outputPath = resolve(ROOT, args.get("output") ?? "out/release/bundles/latest.json");
  const repo = args.get("repo") ?? process.env.GITHUB_REPOSITORY ?? "AriajSarkar/winpop";
  const rawTag = args.get("tag") ?? process.env.GITHUB_REF_NAME ?? `v${conf.version}`;
  const version = (args.get("version") ?? rawTag).replace(/^v/, "");
  const tag = normalizeReleaseTag(rawTag);
  const notes = args.get("notes") ?? process.env.RELEASE_NOTES;

  if (!repo || !version) {
    throw new Error("--repo and --version/--tag are required");
  }

  const manifest = createManifest({
    artifactRoot,
    repo,
    tag,
    version,
    ...(notes ? { notes } : {}),
  });
  mkdirSync(dirname(outputPath), { recursive: true });
  writeFileSync(outputPath, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");

  const rel = relative(ROOT, outputPath).split(sep).join("/");
  console.log(
    `Generated ${rel} (${tag}) with ${Object.keys(manifest.platforms).length} platform target(s)`,
  );
}

if (import.meta.main) {
  main();
}
