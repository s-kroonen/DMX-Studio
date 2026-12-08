# Feature Specification: Desktop UI shell

**Feature Branch**: `feat/DMX-16-ui-shell`

**Created**: 2026-12-08

**Status**: Draft
**Issue**: DMX-16 (record: `docs/items/DMX-16.md`)
**Work type**: feature
**AI level for this work**: ai-assist

**Input**: User description: "DMX-16 desktop UI shell, from docs/items/DMX-16.md (goal, scope,
choices and acceptance criteria are the input)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Arrange the workspace once (Priority: P1)

The operator starts the app on the venue laptop (Windows) or the development machine (Fedora).
The app has one look on both systems, with its own title bar. Panels dock beside and below each
other, stack as tabs, and come loose as floating windows. The operator arranges them once; the
next start shows the same arrangement, as a code editor does.

**Why this priority**: Every later panel (live control, the 3D view, cues) lives in this
workspace. Docking and many windows are the open risk of the UI toolkit (`docs/research/stack-ui.md`),
so they are proven first.

**Independent Test**: Start the app without a stored layout, check the first-start panels, move
and dock panels, restart, and compare.

**Acceptance Scenarios**:

1. **Given** no stored layout, **When** the app starts, **Then** the patch list, the fixture
   properties and the live controls are open and docked.
2. **Given** a panel, **When** the operator drags it onto another panel's edge or tab bar,
   **Then** it docks there or joins that tab group.
3. **Given** a docked panel, **When** the operator drags it out, **Then** it becomes a floating
   window that can be moved, resized and docked again.
4. **Given** an arrangement with docked, stacked and floating panels and a resized main window,
   **When** the app closes and starts again, **Then** the same panels are open in the same places
   and sizes.
5. **Given** a closed panel, **When** the operator opens it from the menu, **Then** it comes back
   docked in its first-start place.
6. **Given** the app on Fedora (Wayland) and on Windows, **When** the operator moves, resizes,
   minimises, maximises and closes the main window with its own title bar, **Then** each works.

---

### User Story 2 - Open, edit and save a venue (Priority: P1)

The operator opens a venue folder, sees its fixtures in the patch list, selects one and edits it
in the fixture properties, and saves. Problems the load or an edit finds are listed, each with
the item it concerns.

**Why this priority**: The venue model (DMX-12) has no screen yet; without one, a venue is edited
by hand in JSON.

**Independent Test**: Open a venue, change a fixture's address and name, save, open it again and
compare; open a venue with a broken file and read the problems.

**Acceptance Scenarios**:

1. **Given** a venue folder, **When** the operator opens it, **Then** the patch list shows every
   fixture with its name, profile, address and group, and a fixture without output is marked.
2. **Given** a selected fixture, **When** the operator changes its name, address, profile,
   position, orientation, invert flags or offsets, **Then** the patch list shows the change and
   the venue is marked as changed.
3. **Given** a change that gives a problem (an overlapping address, a value out of range), **When**
   it is entered, **Then** the problem shows next to the field and in the problems list, and the
   fixture is marked as without output.
4. **Given** a changed venue, **When** the operator saves, **Then** a new load gives the same
   venue, and the venue is no longer marked as changed.
5. **Given** a changed venue, **When** the operator closes the app or opens another venue,
   **Then** the app asks to save, discard or cancel.
6. **Given** a venue with load problems, **When** it opens, **Then** the problems list is shown
   with each problem, its level and the item it concerns.
7. **Given** the operator adds a fixture, removes one, or adds it to or removes it from a group,
   **When** the venue is saved and opened again, **Then** the change is there.

---

### User Story 3 - Blackout and zone protection always in sight (Priority: P2)

A blackout button is visible in every arrangement of panels, and one key triggers it. When zone
protection is off, a warning is visible in every arrangement; switching it off asks for
confirmation. Until the engine exists (DMX-15), both act on the state the engine later reads.

**Why this priority**: Constitution VII: the operator reaches safety controls without searching.
The controls belong to the shell, so their place is fixed now.

**Independent Test**: Close, move and float every panel; check that the blackout button and the
zone protection state stay visible; press the blackout key with focus in a text field.

**Acceptance Scenarios**:

1. **Given** any arrangement of panels, including every panel closed, **When** the operator looks
   at the main window, **Then** the blackout button and the zone protection state are visible.
2. **Given** focus in any panel, including a text field, **When** the operator presses the
   blackout key, **Then** blackout is on and shown.
3. **Given** zone protection on, **When** the operator switches it off, **Then** the app asks for
   confirmation, and after a yes a warning stays visible until protection is on again.
4. **Given** the app starts, **When** the main window opens, **Then** zone protection is on,
   whatever it was at the last close.

---

### Edge Cases

- A stored layout that is missing, broken, or from a later version of the app: the app starts with
  the first-start layout and says so once; it never refuses to start.
- A stored layout that names a panel this version does not have: that panel is left out, the rest
  comes back.
- A floating window stored on a monitor that is no longer connected: it comes back on a visible
  monitor.
- On Wayland the system places separate system windows itself; there the app restores their size
  and docking, and their position where the system allows it.
- The last venue folder is missing or moved: the app starts without a venue and says which folder
  it looked for.
- The venue folder is read-only, or the save fails: the venue stays marked as changed, the error
  names the folder, and nothing is lost in the app.
- A save while the folder was changed outside the app: the save keeps the earlier copy as a backup
  (DMX-12, DMX-24), and the app says a backup was made.
- A very small main window: docked and separate panels keep a minimum size of 240 × 160; the
  blackout button stays visible.
- A second start of the app while it runs: the running app comes to the front, and no second app
  runs (owner, 2026-12-08), so there is never a second engine or output process.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The app MUST draw its own title bar on Windows and Linux, with move, minimise,
  maximise and restore, close, and resizing at the window edges.
- **FR-002**: Panels MUST dock to the edges of the main window and of other panels, stack as tabs,
  and come loose as floating windows that can be docked again.
- **FR-003**: Floating panels MUST also open as separate system windows, so a panel can sit on a
  second monitor (owner, 2026-12-08).
- **FR-019**: A second start of the app while it runs MUST bring the running app to the front and
  end; one app runs at a time.
- **FR-004**: At the first start, and whenever no usable layout is stored, the patch list, the
  fixture properties and the live controls MUST be open and docked. Whenever a venue with
  problems opens, the problems list MUST be open, docked in its first-start place if it was
  closed.
- **FR-005**: The app MUST store the open panels, their docking, tabs, sizes and positions, and the
  main window's size, position and maximised state when it closes, and restore them at the next
  start. The layout is stored per user on that computer, never in the venue folder.
- **FR-006**: A missing, unreadable or unknown stored layout MUST give the first-start layout
  with one notice; a stored panel the app does not know MUST be left out; a window outside every
  connected monitor MUST move onto a visible one.
- **FR-007**: Every panel MUST be reachable from a menu, also after it was closed.
- **FR-008**: The operator MUST be able to create a venue, open a venue folder, save, and save to
  another folder; the app MUST reopen the last venue at the next start.
- **FR-009**: The patch list MUST show every fixture with its name, profile, address and groups,
  mark each fixture without output, and select a fixture for the fixture properties.
- **FR-010**: The fixture properties MUST edit a fixture's name, profile, address, position,
  orientation, invert flags and offsets; the operator MUST be able to add and remove fixtures and
  change the members of groups. Values are checked as they are entered, with the checks of the
  venue model.
- **FR-011**: A problems list MUST show every problem of the open venue with its level, its reason
  and the item it concerns; selecting a problem selects that item.
- **FR-012**: A changed venue MUST be marked as changed; closing the app, opening another venue
  or creating a new one MUST ask to save, discard or cancel.
- **FR-013**: The live controls panel MUST exist in the layout and show the selected fixtures; it
  changes no values until the engine exists (DMX-15).
- **FR-014**: The blackout button MUST be visible in the main window in every arrangement of panels
  and at every window size the app allows; one key MUST trigger blackout from any panel, also with
  focus in a text field.
- **FR-020**: The operator MUST be able to choose the blackout key; the default is Escape
  (owner, 2026-12-08). A key that typing needs (a letter, digit, Space, Enter, Tab, Backspace,
  Delete or an arrow) is refused unless it comes with Ctrl or Alt. The choice is stored per user;
  a missing or unreadable choice gives Escape.
- **FR-015**: Zone protection MUST be on at every start; switching it off MUST ask for
  confirmation; while it is off, a warning MUST be visible in the main window in every arrangement.
- **FR-016**: Blackout and zone protection MUST be state that the engine reads; the UI holds no
  safety rule of its own (constitution VII).
- **FR-017**: The app MUST start and run without a network connection (ASR-8).
- **FR-018**: The UI MUST NOT depend on the output crate, directly or through another crate.

### Key Entities

- **Layout**: the open panels, their docking, tabs, sizes and positions, the floating windows,
  and the main window's size, position and state; stored per user, with a version.
- **Panel**: a named part of the workspace (patch list, fixture properties, live controls,
  problems list); later items add more.
- **Session**: the open venue, its changed mark, the selection, the blackout state and the zone
  protection state.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After a restart, 100% of the open panels come back in the same dock place, tab
  group and size, on Fedora and on Windows.
- **SC-002**: The app shows its main window within 2 seconds of the start on the venue laptop,
  with the last venue open.
- **SC-003**: The operator changes a fixture's address and saves in under 30 seconds, starting
  from the open venue.
- **SC-004**: The blackout key works from every panel, in 100% of tried arrangements.
- **SC-005**: Panels move, dock and resize without visible stutter: the window redraws at 60
  frames per second or the monitor rate with 10 panels open, on the venue laptop.

## Assumptions

- The editing in this item covers fixtures and group members. Profiles come from import and the
  fixture library (DMX-20); the room and zones are edited in the 3D view (DMX-17). The panels show
  the room and zones read-only through their problems.
- The blackout key is the only key binding in this item; other bindings come with the panels that
  need them.
- The UI text is English; other languages are later.
- The layout file is small, private to the user, and holds no personal data.
- The app runs on one venue at a time.

## Proof *(mandatory, dev-standard preset)*

| ID | How it is proven | Kind (test / manual / review) |
|----|------------------|-------------------------------|
| FR-001 | owner moves, resizes, minimises, maximises and closes the window on Fedora (Wayland) and Windows | manual |
| FR-002 | UI test: dock, stack, float and dock again; owner checks on both systems | test |
| FR-003 | owner drags a panel onto a second monitor on both systems | manual |
| FR-004 | UI test: start without a layout, check the open panels; open a venue with problems while the problems list is closed | test |
| FR-005 | UI test: arrange, store, restore, compare | test |
| FR-006 | unit tests: missing, broken, later-version layout, unknown panel, window off screen | test |
| FR-007 | UI test: close each panel and open it from the menu | test |
| FR-008 | UI test: create, open, save, save to another folder; restart reopens the venue | test |
| FR-009 | UI test: patch list over a venue with a fixture without output | test |
| FR-010 | UI test: edit each field, add and remove a fixture, change a group, save and reload | test |
| FR-011 | UI test: venue with load problems; selecting a problem selects its item | test |
| FR-012 | UI test: changed mark; close, open another venue and new venue ask save, discard, cancel | test |
| FR-013 | UI test: the live controls panel shows the selection | test |
| FR-014 | UI test tagged `safety`: blackout button visible in every arrangement and at the minimum size; the key from a text field | test |
| FR-015 | UI test tagged `safety`: protection on at start, confirmation, warning visible while off | test |
| FR-016 | review: blackout and protection are state only, no rule in the UI | review |
| FR-017 | owner starts the app and opens a venue with the network off, on both systems | manual |
| FR-018 | `ARCH_CMD`: no UI crate depends on the output crate | test |
| FR-019 | integration test: a second start ends and the first app gets the request; owner checks the window comes to the front on both systems | test |
| FR-020 | UI test tagged `safety`: choose another key and use it; a typing key is refused; a broken stored choice gives Escape | test |
| SC-001 | owner restarts the app with a full arrangement on both systems | manual |
| SC-002 | owner times the start on the venue laptop | manual |
| SC-003 | owner times the address change | manual |
| SC-004 | the FR-014 UI test over every panel | test |
| SC-005 | owner checks the frame rate with 10 panels on the venue laptop | manual |

## Security & Data *(mandatory, dev-standard preset)*

- **User input** entering the system in this feature: values typed into the fixture properties,
  checked by the venue model before they count; venue folders chosen by the operator, read by the
  venue model with its limits (DMX-12); the stored layout file, read with a size limit and
  replaced by the first-start layout when it does not read; the stored settings file with the
  blackout key, read with a size limit and replaced by Escape when it does not read (FR-020); a
  chosen blackout key, refused when typing needs it.
- **Dangerous operations** reached by that input: file writes to the chosen venue folder through
  the venue model's save (backup rules of DMX-12 and DMX-24); the layout and settings files in
  the user's settings folder. No hardware: the UI reaches no output (FR-018), and blackout and zone
  protection are engine state (FR-016).
- **Secrets and personal data** touched: none; the layout holds window places and the path of the
  last venue.
- **New dependencies**: the UI toolkit, its window layer and a docking library of the stack
  decision (ADR 0002, `docs/research/stack-ui.md`); named, versioned and verified in the plan.
