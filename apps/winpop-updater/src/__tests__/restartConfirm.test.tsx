// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vite-plus/test";
import ConfirmDialog from "@/components/ConfirmDialog";

afterEach(() => {
  cleanup();
});

describe("ConfirmDialog", () => {
  test("confirms, cancels, and swallows Escape while open", () => {
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    const windowKeySpy = vi.fn();
    window.addEventListener("keydown", windowKeySpy);

    try {
      render(
        <ConfirmDialog
          open
          title="Restart Visual Studio Code?"
          body="Save any unsaved work before restarting."
          confirmLabel="Restart app"
          onConfirm={onConfirm}
          onCancel={onCancel}
        />,
      );

      expect(screen.getByRole("dialog")).toBeTruthy();
      fireEvent.keyDown(window, { key: "Escape" });
      expect(onCancel).toHaveBeenCalledTimes(1);
      expect(windowKeySpy).not.toHaveBeenCalled();

      fireEvent.click(screen.getByRole("button", { name: "Restart app" }));
      expect(onConfirm).toHaveBeenCalledTimes(1);
    } finally {
      window.removeEventListener("keydown", windowKeySpy);
    }
  });
});
