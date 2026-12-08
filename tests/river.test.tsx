// @vitest-environment jsdom
import "@testing-library/jest-dom/vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { River } from "../web/src/River";
import type { Passage } from "../web/src/types";

const passage: Passage = {
  id: "p1",
  text: "A passage.",
  word_count: 2,
  features: { transition_gap: 1, sentence_jump: 0, entity_churn: 0, dialogue_density: 0, concreteness: 0, repetition: 0, position: 0 },
  valley_score: 0.9,
  is_valley: true,
  view_label: "Possible attention valley",
  momentum: 0.4,
  explanation: "Possible attention valley.",
  evidence: "predicted",
};

describe("River", () => {
  it("renders Rust-derived metrics and forwards selection", () => {
    const onSelect = vi.fn();
    render(<River passages={[passage]} selectedId={null} onSelect={onSelect} />);
    fireEvent.click(screen.getByRole("button", { name: /Passage 1/ }));
    expect(onSelect).toHaveBeenCalledWith("p1");
    expect(screen.getByRole("img", { name: /Story momentum current/ })).toBeInTheDocument();
  });
});
