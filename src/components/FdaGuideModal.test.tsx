import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { FdaGuideModal } from "./FdaGuideModal";

test("steps name the app and buttons call handlers", () => {
  const onOpen = vi.fn();
  const onRelaunch = vi.fn();
  render(<FdaGuideModal open onOpenSettings={onOpen} onRelaunch={onRelaunch} onClose={() => {}} />);
  expect(screen.getAllByText(/MacCrumbs/).length).toBeGreaterThan(0);
  expect(screen.getByText("전체 디스크 접근 권한")).toBeInTheDocument();
  fireEvent.click(screen.getByText("시스템 설정 열기"));
  fireEvent.click(screen.getByText("MacCrumbs 다시 시작"));
  expect(onOpen).toHaveBeenCalledOnce();
  expect(onRelaunch).toHaveBeenCalledOnce();
});

test("closed renders nothing", () => {
  const { container } = render(
    <FdaGuideModal open={false} onOpenSettings={() => {}} onRelaunch={() => {}} onClose={() => {}} />,
  );
  expect(container).toBeEmptyDOMElement();
});
