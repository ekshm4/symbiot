// Per-screen suggested questions — `01-frontend/05-ai-ui/assistant-panel`,
// behaviour 7: "With an empty conversation, three suggested questions for the
// current screen are shown."
//
// Three, per screen, in the user's words rather than the product's. The point
// is that someone who does not know what to ask can still start; a generic
// "Ask me anything" leaves them exactly where they were.

/** Exactly how many behaviour 7 asks for. */
export const SUGGESTION_COUNT = 3;

const PER_SCREEN: Readonly<Record<string, readonly [string, string, string]>> = {
  home: [
    "What needs me today?",
    "Did anything change since yesterday?",
    "Is this machine healthy?",
  ],
  globe: [
    "Is anything talking somewhere unusual?",
    "Which country do most of my connections go to?",
    "What is this machine talking to right now?",
  ],
  modules: [
    "Which failing check matters most?",
    "What is each module actually watching?",
    "Is anything switched off that should be on?",
  ],
  traffic: [
    "Which program sends the most data out?",
    "Has anything connected somewhere for the first time?",
    "Is any of this traffic unencrypted?",
  ],
  services: [
    "Which services started on their own?",
    "Is anything listening that should not be?",
    "What changed in the services list?",
  ],
  privacy: [
    "What leaves this machine right now?",
    "What has been redacted before being written?",
    "Does any setting send data out?",
  ],
  stream: [
    "What am I looking at here?",
    "Which of these events is worth attention?",
    "Why is this event flagged?",
  ],
};

/** Shown on a screen with no suggestions of its own. */
const FALLBACK: readonly [string, string, string] = [
  "What is going on with this machine?",
  "Is anything here unusual?",
  "What should I look at first?",
];

/**
 * Three questions for `viewId`. An unknown screen gets the generic three
 * rather than nothing: a view registered by a module that shipped after this
 * list must still be able to open the assistant usefully.
 */
export function suggestionsFor(viewId: string): readonly string[] {
  return PER_SCREEN[viewId] ?? FALLBACK;
}

/** The screens with questions of their own, for the test to check coverage. */
export function screensWithSuggestions(): readonly string[] {
  return Object.keys(PER_SCREEN);
}
