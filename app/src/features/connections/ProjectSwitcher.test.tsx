// project-switcher — the five tests `tech.md` names.
//
// Each one asserts both halves: what must be shown AND what must be absent.
// A "renders the list" assertion alone is satisfied by a component that
// renders every machine it was never given, and a "shows the tag" assertion
// alone is satisfied by a component that tags rows in single-machine mode too.

import { describe, it, expect, vi } from "vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  ActionTargetButton,
  AggregatedList,
  ProjectSwitcher,
} from "./ProjectSwitcher";
import {
  createDirectory,
  createMemoryDirectoryStorage,
  type ConnectionsDirectory,
} from "./directory";
import { DIRECTORY_FILE, HOSTILE_NAME, mkMachine, PROJECTS } from "./fixtures";
import type { DirectoryFile } from "./directory";

function dir(file: DirectoryFile = DIRECTORY_FILE) {
  const storage = createMemoryDirectoryStorage(file);
  return { storage, directory: createDirectory({ storage }) };
}

describe("switcher_list", () => {
  it("lists each project with its name and summary", () => {
    render(<ProjectSwitcher directory={dir().directory} />);

    expect(screen.getByText("raspberry pi")).toBeInTheDocument();
    expect(screen.getByTestId("summary-p-pi")).toHaveTextContent("3 nodes");
    expect(screen.getByTestId("summary-p-local")).toHaveTextContent("1 nodes");
    // An orchestrated project does not repeat its own count: SECTION.md's
    // "4 VPS · orchestrated" would otherwise read "4 VPS · 2 orchestrated".
    expect(screen.getByTestId("summary-p-vps")).toHaveTextContent("orchestrated");
    expect(screen.getByTestId("summary-p-vps")).not.toHaveTextContent("2");
  });

  it("gives every machine a state dot carrying its own state", () => {
    render(<ProjectSwitcher directory={dir().directory} />);

    expect(screen.getByTestId("dot-pi-1")).toHaveAttribute("data-state", "connected");
    expect(screen.getByTestId("dot-pi-2")).toHaveAttribute("data-state", "offline");
    expect(screen.getByTestId("dot-pi-3")).toHaveAttribute("data-state", "connecting");
    // The dot is not colour-only: a screen reader hears the state too.
    expect(screen.getByLabelText("pi-2 is offline")).toBeInTheDocument();
  });

  it("shows no machine it was not given, and says so when there is nothing", () => {
    const { unmount } = render(<ProjectSwitcher directory={dir().directory} />);
    // The negative half: this id exists nowhere in the fixture.
    expect(screen.queryByTestId("machine-vps-z")).toBeNull();
    unmount();

    render(<ProjectSwitcher directory={dir({ projects: [], machines: [], selection: null }).directory} />);
    expect(screen.getByText("No projects yet")).toBeInTheDocument();
    // An empty directory must not render a project list frame at all, or an
    // empty switcher and a switcher whose load failed look the same.
    expect(screen.queryByTestId("project-list")).toBeNull();
    expect(screen.queryByText("raspberry pi")).toBeNull();
  });

  it("renders a hostile machine name as text, not markup (P5)", () => {
    const file: DirectoryFile = {
      projects: [PROJECTS[0]],
      machines: [mkMachine({ id: "evil", name: HOSTILE_NAME, projectId: "p-local" })],
      selection: null,
    };
    const { container } = render(<ProjectSwitcher directory={dir(file).directory} />);

    expect(screen.getByText(HOSTILE_NAME)).toBeInTheDocument();
    // The name is in the document as a string and NOT as an element. The
    // escaped form must be what landed in the markup: asserting only "no <img>"
    // would also hold for a component that dropped the name entirely.
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("[onerror]")).toBeNull();
    expect(container.innerHTML).toContain("&lt;img src=x onerror=");
  });
});

describe("active_and_aggregate", () => {
  it("makes the clicked machine active for every view", async () => {
    const { directory } = dir();
    render(<ProjectSwitcher directory={directory} />);

    expect(directory.activeId()).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "pi-1" }));

    expect(directory.activeId()).toBe("pi-1");
    expect(screen.getByText("ACTIVE")).toBeInTheDocument();
    // Exactly one machine is active: selecting a second must deselect the first.
    await userEvent.click(screen.getByRole("button", { name: "pi-2" }));
    expect(directory.activeId()).toBe("pi-2");
    expect(screen.getAllByText("ACTIVE")).toHaveLength(1);
  });

  it("aggregates a multi-machine project and tags merged rows by machine", async () => {
    const { directory } = dir();
    const items: Record<string, string[]> = {
      "pi-1": ["sshd"],
      "pi-2": ["nginx"],
      "pi-3": [],
    };
    function Harness({ d }: { d: ConnectionsDirectory }) {
      return (
        <>
          <ProjectSwitcher directory={d} />
          <AggregatedList
            directory={d}
            caption="processes"
            itemsFor={(m) => items[m.id] ?? []}
            rowKey={(t) => `${t.machineId}-${t.item}`}
            renderItem={(it) => it}
          />
        </>
      );
    }
    render(<Harness d={directory} />);

    // Single machine first: only that machine's rows, and NO machine tag.
    await userEvent.click(screen.getByRole("button", { name: "pi-1" }));
    expect(screen.getByLabelText("processes")).toHaveAttribute("data-aggregated", "false");
    expect(screen.getByText("sshd")).toBeInTheDocument();
    expect(screen.queryByText("nginx")).toBeNull();
    expect(screen.queryByTestId("tag-pi-1-sshd")).toBeNull();

    // Now the whole project: both machines' rows, each tagged.
    await userEvent.click(screen.getByRole("button", { name: "raspberry pi" }));
    expect(screen.getByLabelText("processes")).toHaveAttribute("data-aggregated", "true");
    expect(screen.getByText("sshd")).toBeInTheDocument();
    expect(screen.getByText("nginx")).toBeInTheDocument();
    expect(screen.getByTestId("tag-pi-1-sshd")).toHaveTextContent("pi-1");
    expect(screen.getByTestId("tag-pi-2-nginx")).toHaveTextContent("pi-2");
    expect(screen.getByText("AGGREGATED")).toBeInTheDocument();
  });

  it("offers no aggregate control for a project holding one machine", () => {
    render(<ProjectSwitcher directory={dir().directory} />);

    // "this machine" is both a project name and its only machine's name. The
    // project must not be clickable: there is nothing to aggregate, and a
    // button that silently does nothing is worse than no button.
    expect(screen.getAllByRole("button", { name: "this machine" })).toHaveLength(1);
    expect(screen.getByRole("button", { name: "raspberry pi" })).toBeInTheDocument();
  });
});

describe("plans_single_agent", () => {
  it("targets the one active Agent without asking", async () => {
    const { directory } = dir();
    const onTarget = vi.fn();
    render(
      <>
        <ProjectSwitcher directory={directory} />
        <ActionTargetButton directory={directory} label="Kill process" onTarget={onTarget} />
      </>,
    );
    await userEvent.click(screen.getByRole("button", { name: "pi-2" }));
    await userEvent.click(screen.getByRole("button", { name: "Kill process" }));

    expect(onTarget).toHaveBeenCalledTimes(1);
    expect(onTarget).toHaveBeenCalledWith("pi-2");
    // The negative half: no chooser appears when the target is unambiguous.
    expect(screen.queryByRole("group", { name: "Which machine?" })).toBeNull();
  });

  it("asks which machine in aggregated mode and then targets exactly one", async () => {
    const { directory } = dir();
    const onTarget = vi.fn();
    render(
      <>
        <ProjectSwitcher directory={directory} />
        <ActionTargetButton directory={directory} label="Kill process" onTarget={onTarget} />
      </>,
    );
    await userEvent.click(screen.getByRole("button", { name: "raspberry pi" }));
    await userEvent.click(screen.getByRole("button", { name: "Kill process" }));

    // Nothing has been targeted yet — the question is still open. A handler
    // that quietly picked the first machine would pass without this.
    expect(onTarget).not.toHaveBeenCalled();
    const chooser = screen.getByRole("group", { name: "Which machine?" });
    expect(chooser).toBeInTheDocument();

    // Scoped to the chooser: "pi-3" is also the switcher's own machine button,
    // and clicking that one would make the plan active rather than target it.
    await userEvent.click(within(chooser).getByRole("button", { name: "pi-3" }));
    expect(onTarget).toHaveBeenCalledTimes(1);
    expect(onTarget).toHaveBeenCalledWith("pi-3");
    expect(screen.queryByRole("group", { name: "Which machine?" })).toBeNull();
  });

  it("does not ask when the action came from a row that names its machine", async () => {
    const { directory } = dir();
    const onTarget = vi.fn();
    render(
      <>
        <ProjectSwitcher directory={directory} />
        <ActionTargetButton directory={directory} label="Kill process"
                            onMachineId="pi-2" onTarget={onTarget} />
      </>,
    );
    await userEvent.click(screen.getByRole("button", { name: "raspberry pi" }));
    await userEvent.click(screen.getByRole("button", { name: "Kill process" }));

    expect(onTarget).toHaveBeenCalledWith("pi-2");
    expect(screen.queryByRole("group", { name: "Which machine?" })).toBeNull();
  });
});

describe("project_crud", () => {
  it("creates a project and persists it", async () => {
    const { storage, directory } = dir();
    render(<ProjectSwitcher directory={directory} editable />);

    expect(screen.queryByText("edge nodes")).toBeNull();
    await userEvent.type(screen.getByLabelText("Project name"), "edge nodes");
    await userEvent.click(screen.getByRole("button", { name: "Create project" }));

    expect(screen.getByText("edge nodes")).toBeInTheDocument();
    expect(storage.read()?.projects.map((p) => p.name)).toContain("edge nodes");
  });

  it("renames a project without renaming any other", async () => {
    const { storage, directory } = dir();
    render(<ProjectSwitcher directory={directory} editable />);

    await userEvent.click(screen.getByRole("button", { name: "Rename raspberry pi" }));
    const field = screen.getByLabelText("New project name");
    await userEvent.clear(field);
    await userEvent.type(field, "pi cluster");
    await userEvent.click(screen.getByRole("button", { name: "Save name" }));

    expect(screen.getByText("pi cluster")).toBeInTheDocument();
    expect(screen.queryByText("raspberry pi")).toBeNull();
    // The other projects are untouched — a rename that rewrote every row would
    // otherwise pass on the one name the test looked at.
    expect(storage.read()?.projects.map((p) => p.name))
      .toEqual(["this machine", "pi cluster", "4 VPS"]);
  });

  it("moves a machine between projects and leaves the old project without it", async () => {
    const { storage, directory } = dir();
    render(<ProjectSwitcher directory={directory} editable />);

    expect(screen.getByTestId("project-p-pi")).toContainElement(screen.getByTestId("machine-pi-2"));
    await userEvent.click(screen.getByRole("button", { name: "Move pi-2" }));
    await userEvent.click(screen.getByRole("button", { name: "Move to 4 VPS" }));

    expect(screen.getByTestId("project-p-vps")).toContainElement(screen.getByTestId("machine-pi-2"));
    expect(screen.getByTestId("project-p-pi")).not.toContainElement(screen.getByTestId("machine-pi-2"));
    // The counts follow the move, so the summary cannot be a stale literal.
    expect(screen.getByTestId("summary-p-pi")).toHaveTextContent("2 nodes");
    expect(storage.read()?.machines.find((m) => m.id === "pi-2")?.projectId).toBe("p-vps");
  });
});

describe("selection_persists", () => {
  it("restores the active machine from storage on the next start", async () => {
    const { storage, directory } = dir();
    render(<ProjectSwitcher directory={directory} />);
    await userEvent.click(screen.getByRole("button", { name: "pi-3" }));

    // A "restart": a brand-new directory over the same bytes. Nothing of the
    // first instance survives, which is the only way to prove the file is
    // doing the remembering and not a module-level variable.
    const restarted = createDirectory({ storage });
    expect(restarted.activeId()).toBe("pi-3");
    expect(restarted.selection()).toEqual({ kind: "machine", id: "pi-3" });
  });

  it("restores an aggregated project selection too", async () => {
    const { storage, directory } = dir();
    render(<ProjectSwitcher directory={directory} />);
    await userEvent.click(screen.getByRole("button", { name: "raspberry pi" }));

    const restarted = createDirectory({ storage });
    expect(restarted.selection()).toEqual({ kind: "project", id: "p-pi" });
    // Aggregated mode has no single active Agent. Returning one here would let
    // a plan run on a machine the user never chose.
    expect(restarted.activeId()).toBeNull();
  });

  it("starts with nothing selected when storage is empty", () => {
    // The negative half. Without it, a `selection_persists` that always
    // returned "pi-3" would pass the two tests above.
    const fresh = createDirectory({ storage: createMemoryDirectoryStorage(DIRECTORY_FILE) });
    expect(fresh.selection()).toBeNull();
    expect(fresh.activeId()).toBeNull();

    const blank = createDirectory({ storage: createMemoryDirectoryStorage(null) });
    expect(blank.list()).toEqual([]);
    expect(blank.projects()).toEqual([]);
  });
});
