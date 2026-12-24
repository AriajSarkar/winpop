// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vite-plus/test";
import AutoUpdatePrompt from "@/components/AutoUpdatePrompt";

afterEach(() => {
  cleanup();
});

describe("AutoUpdatePrompt", () => {
  test("defaults to manual choice and forwards selected reminder interval", () => {
    const onChoose = vi.fn();
    render(<AutoUpdatePrompt initialReminder="hours6" onChoose={onChoose} />);

    fireEvent.click(screen.getByLabelText("Reminders"));
    fireEvent.click(screen.getByRole("option", { name: "Daily" }));
    fireEvent.click(screen.getByRole("button", { name: "Keep manual (ask me)" }));
    expect(onChoose).toHaveBeenCalledWith("manual", "daily");

    fireEvent.click(screen.getByRole("button", { name: "Auto-update apps in background" }));
    expect(onChoose).toHaveBeenCalledWith("auto-user-apps", "daily");
  });
});
