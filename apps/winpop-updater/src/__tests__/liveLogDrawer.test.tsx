// @vitest-environment happy-dom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vite-plus/test";
import LiveLogDrawer from "@/components/LiveLogDrawer";

let emitLog: ((line: string) => void) | null = null;

vi.mock("@/lib/tauri", () => ({
  api: {
    onLog: vi.fn((cb: (line: string) => void) => {
      emitLog = cb;
      return Promise.resolve(() => {
        emitLog = null;
      });
    }),
  },
}));

afterEach(() => {
  cleanup();
  emitLog = null;
});

describe("LiveLogDrawer", () => {
  test("shows resize handle only when open and resizes via drag and keyboard", () => {
    const { rerender } = render(<LiveLogDrawer open={false} onToggle={vi.fn()} />);
    expect(screen.queryByRole("separator", { name: "Resize update log drawer" })).toBeNull();

    rerender(<LiveLogDrawer open onToggle={vi.fn()} />);
    const handle = screen.getByRole("separator", { name: "Resize update log drawer" });
    const log = screen.getByRole("log", { name: "Update command output" });

    expect(log.style.height).toBe("160px");

    fireEvent.pointerDown(handle, { button: 0, clientY: 400 });
    fireEvent.pointerMove(window, { clientY: 320 });
    fireEvent.pointerUp(window);
    expect(log.style.height).toBe("240px");

    fireEvent.keyDown(handle, { key: "ArrowDown" });
    expect(log.style.height).toBe("216px");

    fireEvent.keyDown(handle, { key: "ArrowUp" });
    expect(log.style.height).toBe("240px");
  });

  test("colorizes command/status lines and toggles Jump to latest when scrolled up", async () => {
    render(<LiveLogDrawer open onToggle={vi.fn()} />);
    const log = screen.getByRole("log", { name: "Update command output" });
    const scrollToSpy = vi.fn();
    Object.defineProperty(log, "scrollTo", { value: scrollToSpy, configurable: true });
    Object.defineProperty(log, "scrollHeight", { value: 600, configurable: true });
    Object.defineProperty(log, "clientHeight", { value: 160, configurable: true });
    Object.defineProperty(log, "scrollTop", { value: 440, writable: true, configurable: true });

    await act(async () => {
      await Promise.resolve();
      emitLog?.("$ aptdcon --upgrade code");
      emitLog?.("ERROR: lock held");
      emitLog?.("Done: updated 1 item(s) via APT.");
    });

    expect(screen.getByText("$ aptdcon --upgrade code").className).toContain("wup-terminal-accent");
    expect(screen.getByText("ERROR: lock held").className).toContain("wup-terminal-danger");
    expect(screen.getByText("Done: updated 1 item(s) via APT.").className).toContain(
      "wup-terminal-success",
    );
    expect(scrollToSpy).toHaveBeenCalled();

    Object.defineProperty(log, "scrollHeight", { value: 900, configurable: true });
    log.scrollTop = 500;
    fireEvent.scroll(log);
    expect(screen.queryByRole("button", { name: "Jump to latest" })).toBeNull();

    log.scrollTop = 100;
    fireEvent.scroll(log);
    const jumpBtn = screen.getByRole("button", { name: "Jump to latest" });
    fireEvent.click(jumpBtn);
    expect(screen.queryByRole("button", { name: "Jump to latest" })).toBeNull();
  });
});
