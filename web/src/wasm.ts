import init, * as generated from "../generated/story_current";
import type { StoryProject, StoryWasm } from "./types";

let runtime: StoryWasm | undefined;

export async function loadWasm(): Promise<StoryWasm> {
  if (runtime !== undefined) return runtime;
  await init();
  runtime = generated as unknown as StoryWasm;
  return runtime;
}

export function parseProject(json: string): StoryProject {
  return JSON.parse(json) as StoryProject;
}

export function messageFrom(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}

