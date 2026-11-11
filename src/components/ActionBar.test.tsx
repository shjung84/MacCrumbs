import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { ActionBar } from "./ActionBar";

test("empty selection disables clean and hides clear", () => {
  render(<ActionBar count={0} rmBytes={0} trashBytes={0} disabled={false} onClear={vi.fn()} onClean={vi.fn()} />);
  expect(screen.getByText("정리할 항목을 선택하세요")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: /선택 항목 정리/ })).toBeDisabled();
  expect(screen.queryByRole("button", { name: "선택 해제" })).toBeNull();
});

test("selection shows count and fires handlers", () => {
  const onClean = vi.fn();
  const onClear = vi.fn();
  render(<ActionBar count={3} rmBytes={1000} trashBytes={0} disabled={false} onClear={onClear} onClean={onClean} />);
  expect(screen.getByText("3개 파일")).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: /선택 항목 정리/ }));
  fireEvent.click(screen.getByRole("button", { name: "선택 해제" }));
  expect(onClean).toHaveBeenCalled();
  expect(onClear).toHaveBeenCalled();
});
