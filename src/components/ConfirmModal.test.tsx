import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { ConfirmModal } from "./ConfirmModal";

test("running app shows warning and quit-and-clean button", () => {
  const onConfirm = vi.fn();
  const onQuit = vi.fn();
  render(
    <ConfirmModal
      open
      count={4}
      rmBytes={0}
      trashBytes={1e9}
      running={[{ bundle: "com.lemon.lvoverseas", name: "CapCut" }]}
      onCancel={() => {}}
      onConfirm={onConfirm}
      onQuitAndConfirm={onQuit}
    />,
  );
  expect(screen.getByText(/CapCut 실행 중/)).toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "CapCut 종료하고 정리" }));
  expect(onQuit).toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "실행 중인 건 빼고 정리" }));
  expect(onConfirm).toHaveBeenCalled();
});

test("no running app keeps single confirm button", () => {
  render(<ConfirmModal open count={1} rmBytes={10} trashBytes={0} onCancel={() => {}} onConfirm={() => {}} />);
  expect(screen.getByRole("button", { name: "정리 실행" })).toBeInTheDocument();
  expect(screen.queryByText(/실행 중/)).toBeNull();
});
