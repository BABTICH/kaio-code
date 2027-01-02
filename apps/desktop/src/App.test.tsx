import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { App } from "./App";

describe("App", () => {
  it("renders the Kaio Code title and tagline", () => {
    render(<App />);
    expect(screen.getByText("Kaio Code")).toBeTruthy();
    expect(screen.getByText("Any agent. One memory.")).toBeTruthy();
  });
});
