// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vite-plus/test";
import SelectMenu from "@/components/SelectMenu";

const OPTIONS = [
  { value: "hours6", label: "Every 6 hours" },
  { value: "daily", label: "Daily" },
  { value: "weekly", label: "Weekly" },
  { value: "off", label: "No reminders (Off)" },
] as const;

afterEach(() => {
  cleanup();
});

describe("SelectMenu", () => {
  test("opens on click, selects an option, and closes", () => {
    const onChange = vi.fn();
    render(
      <SelectMenu
        ariaLabel="Reminder schedule"
        value="hours6"
        options={OPTIONS}
        onChange={onChange}
      />,
    );

    const trigger = screen.getByRole("combobox", { name: "Reminder schedule" });
    expect(trigger.getAttribute("aria-expanded")).toBe("false");

    fireEvent.click(trigger);
    expect(trigger.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getByRole("listbox")).toBeTruthy();

    fireEvent.click(screen.getByRole("option", { name: "Weekly" }));
    expect(onChange).toHaveBeenCalledWith("weekly");
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  test("supports ArrowDown, Home, End, and Enter keyboard selection", () => {
    const onChange = vi.fn();
    render(
      <SelectMenu
        ariaLabel="Reminder schedule"
        value="hours6"
        options={OPTIONS}
        onChange={onChange}
      />,
    );

    const trigger = screen.getByRole("combobox", { name: "Reminder schedule" });
    fireEvent.keyDown(trigger, { key: "ArrowDown" });
    fireEvent.keyDown(trigger, { key: "End" });
    fireEvent.keyDown(trigger, { key: "Enter" });
    expect(onChange).toHaveBeenCalledWith("off");

    fireEvent.keyDown(trigger, { key: "Enter" });
    fireEvent.keyDown(trigger, { key: "Home" });
    fireEvent.keyDown(trigger, { key: "ArrowDown" });
    fireEvent.keyDown(trigger, { key: " " });
    expect(onChange).toHaveBeenCalledWith("daily");
  });

  test("closes on Escape without bubbling to window keydown listeners", () => {
    const windowKeySpy = vi.fn();
    window.addEventListener("keydown", windowKeySpy);
    try {
      render(
        <SelectMenu
          ariaLabel="Reminder schedule"
          value="hours6"
          options={OPTIONS}
          onChange={vi.fn()}
        />,
      );

      const trigger = screen.getByRole("combobox", { name: "Reminder schedule" });
      fireEvent.click(trigger);
      fireEvent.keyDown(trigger, { key: "Escape" });

      expect(screen.queryByRole("listbox")).toBeNull();
      expect(windowKeySpy).not.toHaveBeenCalled();
    } finally {
      window.removeEventListener("keydown", windowKeySpy);
    }
  });

  test("closes on outside pointerdown and Tab", () => {
    render(
      <div>
        <button type="button">Outside</button>
        <SelectMenu
          ariaLabel="Reminder schedule"
          value="daily"
          options={OPTIONS}
          onChange={vi.fn()}
        />
      </div>,
    );

    const trigger = screen.getByRole("combobox", { name: "Reminder schedule" });
    fireEvent.click(trigger);
    fireEvent.pointerDown(screen.getByRole("button", { name: "Outside" }));
    expect(screen.queryByRole("listbox")).toBeNull();

    fireEvent.click(trigger);
    fireEvent.keyDown(trigger, { key: "Tab" });
    expect(screen.queryByRole("listbox")).toBeNull();
  });
});
