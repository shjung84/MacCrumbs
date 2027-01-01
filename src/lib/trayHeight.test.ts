import { expect, test } from "vitest";
import { trayHeight } from "./trayHeight";

test("follows summary height, grows for taller detail up to the cap", () => {
  expect(trayHeight(486, null)).toBe(486);
  expect(trayHeight(486, 320)).toBe(486);
  expect(trayHeight(486, 530)).toBe(530);
  expect(trayHeight(486, 900)).toBe(560);
  expect(trayHeight(600, 900)).toBe(600);
});
