import { describe, expect, test } from "bun:test";
import { applyVersionToContent, parseVersionsToml } from "./versions";

describe("VERSIONS.toml manager", () => {
  test("parses [apps] entries and strips optional leading v", () => {
    expect(parseVersionsToml('[apps]\ntask-manager = "v0.2.0"\n')).toEqual({
      "task-manager": "0.2.0",
    });
    expect(() => parseVersionsToml('[apps]\ntask-manager = "bad"\n')).toThrow();
  });

  test("updates json, Cargo.toml, build.toml, and README artifact filenames", () => {
    expect(
      applyVersionToContent(
        { file: "package.json", kind: "json" },
        '{\n  "name": "winpop-taskmgr",\n  "version": "0.1.0"\n}\n',
        "0.2.1",
      ),
    ).toContain('"version": "0.2.1"');

    expect(
      applyVersionToContent(
        { file: "Cargo.toml", kind: "cargo-package" },
        '[package]\nname = "x"\nversion = "0.1.0"\n[dependencies]\nserde = { version = "1" }\n',
        "0.2.1",
      ),
    ).toContain('version = "0.2.1"\n[dependencies]\nserde = { version = "1" }');

    expect(
      applyVersionToContent(
        { file: "build.toml", kind: "build-toml-app", match: "winpop-taskmgr" },
        '[[apps]]\npkg = "winpop-taskmgr"\nversion = "0.1.0"\n',
        "0.2.1",
      ),
    ).toContain('version = "0.2.1"');

    const readme = applyVersionToContent(
      { file: "README.md", kind: "readme-artifacts", match: "task-manager" },
      "task-manager_0.1.0_amd64.deb\ntask-manager-0.1.0-linux-x86_64.AppImage\ncd task-manager-0.1.0-linux-x86_64\n",
      "0.2.1",
    );
    expect(readme).toContain("task-manager_0.2.1_amd64.deb");
    expect(readme).toContain("task-manager-0.2.1-linux-x86_64.AppImage");
    expect(readme).toContain("cd task-manager-0.2.1-linux-x86_64");
  });
});
