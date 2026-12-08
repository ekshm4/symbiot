// The App testkit (inc-0 step 0). Fake services for building screens with no
// Agent; the fixtures are the same ones `mock-agent` replays.
export { FakeAgentClient, FakeAgentDirectory } from "./fakeAgent";
export type { FakeAgentOptions } from "./fakeAgent";
export { loadScenario, loadTools } from "./fixtures";
export type { LoadedScenario } from "./fixtures";
