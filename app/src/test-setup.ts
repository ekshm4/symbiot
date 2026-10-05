import "@testing-library/jest-dom/vitest";
import { afterEach } from "vitest";
import { cleanup } from "@testing-library/react";

// React Testing Library auto-cleans only when Vitest `globals` is on, because
// it hooks a GLOBAL afterEach. This project runs with globals: false (explicit
// imports), so cleanup has to be registered here. Without it, renders pile up
// across tests in a file and queries fail with "found multiple elements" —
// which looks like a component bug and is not one.
afterEach(cleanup);
