import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  createManifest,
  detectArch,
  detectArtifact,
  normalizeReleaseTag,
} from "./generate-updater-manifest";

describe("generate-updater-manifest", () => {
  test("detects supported installer artifacts and architectures", () => {
    expect(detectArtifact("task-manager_0.1.0_amd64.deb")).toEqual({
      os: "linux",
      installer: "deb",
    });
    expect(detectArtifact("task-manager-0.1.0-linux-x86_64.AppImage")).toEqual({
      os: "linux",
      installer: "appimage",
    });
    expect(detectArtifact("task-manager_0.1.0_amd64.deb.sig")).toBeNull();
    expect(detectArch("task-manager_0.1.0_amd64.deb", "linux")).toBe("x86_64");
  });

  test("preserves prefixed release tags without double-prefixing v", () => {
    expect(normalizeReleaseTag("0.1.3")).toBe("v0.1.3");
    expect(normalizeReleaseTag("v0.1.2")).toBe("v0.1.2");
    expect(normalizeReleaseTag("taskmgr-v0.1.3")).toBe("taskmgr-v0.1.3");
    expect(normalizeReleaseTag("updates-v0.1.1")).toBe("updates-v0.1.1");
  });

  test("builds latest.json only for artifacts pairing with non-empty .sig files", () => {
    const dir = mkdtempSync(join(tmpdir(), "winpop-manifest-"));
    try {
      writeFileSync(join(dir, "task-manager_0.2.0_amd64.deb"), "deb");
      writeFileSync(join(dir, "task-manager_0.2.0_amd64.deb.sig"), "SIG_DEB\n");
      writeFileSync(join(dir, "task-manager-0.2.0-linux-x86_64.AppImage"), "appimage");
      writeFileSync(join(dir, "task-manager-0.2.0-linux-x86_64.AppImage.sig"), "SIG_APP\n");
      writeFileSync(join(dir, "unsigned.deb"), "unsigned");

      const manifest = createManifest({
        artifactRoot: dir,
        repo: "AriajSarkar/winpop",
        tag: "v0.2.0",
        version: "0.2.0",
      });

      expect(manifest.version).toBe("0.2.0");
      expect(manifest.platforms["linux-x86_64-deb"]).toEqual({
        signature: "SIG_DEB",
        url: "https://github.com/AriajSarkar/winpop/releases/download/v0.2.0/task-manager_0.2.0_amd64.deb",
      });
      expect(manifest.platforms["linux-x86_64-appimage"]).toEqual({
        signature: "SIG_APP",
        url: "https://github.com/AriajSarkar/winpop/releases/download/v0.2.0/task-manager-0.2.0-linux-x86_64.AppImage",
      });
      expect(Object.keys(manifest.platforms)).toHaveLength(2);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
