import { describe, expect, test } from "vite-plus/test";
import { classifyUpdateSize, formatBytes, formatUpdateSize, parseSemver, progressPercent } from "@/lib/appUpdate";

describe("appUpdate helpers", () => {
  test("parses semver and classifies major/minor/patch changes", () => {
    expect(parseSemver("v1.2.3-rc.1")).toEqual({ major: 1, minor: 2, patch: 3 });
    expect(parseSemver("bad")).toBeNull();
    expect(classifyUpdateSize("0.1.0", "0.1.1")).toBe("patch");
    expect(classifyUpdateSize("0.1.0", "0.2.0")).toBe("minor");
    expect(classifyUpdateSize("0.1.0", "1.0.0")).toBe("major");
    expect(classifyUpdateSize("0.1.0", "0.1.0")).toBe("same");
    expect(formatUpdateSize("minor")).toBe("Feature update");
  });

  test("formats download progress and byte sizes safely", () => {
    expect(
      progressPercent({ phase: "downloading", downloadedBytes: 512, contentLength: 1024 }),
    ).toBe(50);
    expect(progressPercent({ phase: "downloading", downloadedBytes: 10, contentLength: null })).toBeNull();
    expect(formatBytes(0)).toBe("Unknown size");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(15 * 1024 * 1024)).toBe("15 MB");
  });
});
