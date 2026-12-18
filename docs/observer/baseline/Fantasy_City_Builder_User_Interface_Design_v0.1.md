# User Interface Design Document

**Fantasy Observer  |  A Fantasy City Builder  •  v0.1  •  December 18, 2026**  
Design baseline • GDD v0.2 Review 46 and TDD v0.1 revision 2. Trial values require validation.

**Approved direction • Review 46**  |  Custom Rust engine with wgpu rendering. Windows desktop first. Phase G tests the procedural asset pipeline and stylized, hand-painted fantasy look before the first playable village. Browser delivery through WebAssembly and WebGPU depends on G12. This revision covers design only.

**03 of 04  /  UID**  
This document specifies screen behavior, information hierarchy, navigation, proposed controls and low-fidelity layout mockups. Each mockup uses sample city data. Bold words within layouts are controls or headings. Detailed art and measured usability results remain future work.

### Title screen and navigation

Display **Fantasy Observer** above **A Fantasy City Builder**. Credit OldManObserver as developer and Tiki Tropical LLC as publisher. Use “Powered by Observer Engine” on the introductory screen. Open **Observer World Builder** from Creative Mode and **Observer Chronicles** from the history menu. **Observer Studio** remains an internal asset editor pending a separate release decision.

## 1. Design direction

Keep the city visible. Let a new player make a useful change from the first inspector panel. Give experienced players the option to expand capacity, schedules, historical evidence and calculations. Any alert should lead to the affected place, the cause and at least one available response. When no remedy exists, say what must change first.

Use restrained dark slate panels, warm ivory text, bronze trim and muted parchment for archive pages. Draw decorative knots and heraldry in headers, leaving dense numbers on plain backgrounds. Use a readable sans serif for controls and tables, a serif for historical headings and tabular numerals for resources. Unlike a modern dashboard, important changes should also be visible in the street through queues, signs, shutters, lighting and wear.

### Shared visual language

| Meaning | Symbol and pattern | Text example |
| --- | --- | --- |
| Operating | Solid outline and check | Open · 2 staffed bays |
| Planned | Dashed line and ruler | Draft · no land reserved |
| Reserved | Hatched fill and flag | Reserved for East Avenue |
| At risk | Triangle and diagonal bands | Food for 2 days |
| Blocked | Crossed barrier and solid outline | No cart entrance |
| Outdated | Clock and faded boundary | Last surveyed 18 days ago |
| Uncertain | Dotted edge and question mark | Stone yield estimated |
| Historical | Date ribbon and book | Year 412 · viewing only |

Avoid relying on color for eligibility, warnings or direction. Represent each community through names and configurable emblems. Pair icons with labels until compact mode is explicitly enabled.

## 2. Navigation

```mermaid
flowchart TD
    A["Main menu"] --> B["New game or World Manager"]
    A --> C["Continue or load"]
    A --> D["Archives"]
    A --> E["Creative tools and scenarios"]
    B --> F["Founding review"]
    F --> G["Live city"]
    C --> G
    G --> H["Build and plan"]
    G --> I["Inspect and follow"]
    G --> J["Council and realm"]
    G --> D
    I --> K["Walk, ride or spectate"]
    K --> I
    D --> L["Playable checkpoint"]
    L --> B
    E --> M["Isolated test world"]
    M --> E
```

Back restores previous subject, map position, layer, selection, filters and scroll position. The archive carries its own date. Returning to live play restores the prior live speed unless an alert paused it. Entering an earlier playable date always opens a separate branch with a clear summary of what will be copied.

## 3. Screens and entry conditions

| ID | Screen | Primary action | Important alternate or failure state |
| --- | --- | --- | --- |
| UI01 | Main menu | Continue the named world and civilization | Show latest verified date. Offer recovery when an interrupted save exists. |
| UI02 | New game | Quick Start or Advanced Setup | Reuse a template or start a guided game that remains playable. |
| UI03 | World Manager | Create, inspect, duplicate or import a world | Show source, branch, dependencies, size and missing content. |
| UI04 | Founding review | Choose a viable site and arrive | Compare resources, initial risk and arrival party before spending. |
| UI05 | City | Manage time, build, inspect and follow | Preserve control during pausing, alerts and layer switches. |
| UI06 | Plans and construction | Draw, compare, reserve or authorize | Explain stale estimates, ownership and displacement before approval. |
| UI07 | Zoning and development | Paint frontage and inspect applications | Differentiate blocked, unaffordable and merely unchosen lots. |
| UI08 | People and institutions | Follow, favorite, compare, appoint | Show consent, authority, family, tenure and knowledge limits. |
| UI09 | Trade and transport | Trace a shipment or bottleneck | Show queue, detour, duty, owner and custodian independently. |
| UI10 | Public services and finance | Diagnose shortfall and compare policy | Separate budget, available funds, commitments and forecast. |
| UI11 | Realm and diplomacy | Appoint governors, negotiate, inspect boundaries | Show the scope, duration and expected effect of each action. |
| UI12 | Chronicle and archives | Find a date, compare perspectives, replay or export | Label unknown facts and reconstruction. Keep viewing separate from branching. |
| UI13 | Creator workspace | Edit, validate, test and share | Report invalid rules by selection and preserve the original draft. |
| UI14 | Exploration | Walk, ride, follow or spectate | Return to the previous planner view at any time. |
| UI15 | Settings and accessibility | Adjust controls, alerts, challenge and presentation | Identify locked generation settings and affected achievements. |
| UI16 | Observer Studio | Preview and compare generated assets | Preserve locks and the last valid variant. |
| UI17 | Graphics and scene review | Adjust visual quality and compare captures | Revert unsafe settings and expose browser limitations. |

Main menu secondary actions include scenarios, creative mode, community content, achievements, settings, credits and exit. An unavailable sharing service never blocks local play.

## 4. Wireframe A • Founding review

| World and history | Candidate site | Founding party |
| --- | --- | --- |
| **Alder Basin** · Year 812 | **East Ford** · Surface | **24 residents** · 8 households |
| World age and history detail | River, ford, meadow and quarry | Humans and dwarves |
| **Inspect timeline** | **Switch layers** · **Compare sites** | **Review families** |
| **Reroll unlocked features** | First food expected by day 15 | 30 days of starting food |
| **Back** | **Save template** | **Found settlement** |

Quick Start presents settlement name, suggested site and challenge preset. Advanced Setup exposes geography, world age, founders, loadout, government, succession, ruler appearance, heraldry and visibility. Preserve the selected family templates when comparing sites. A world reroll lists dependent changes and leaves the last accepted world available.

**Challenge control.** Provide a segmented horizontal meter with a text label and separate contributions for economy, environment, conflict and recovery. Mark the estimate as advisory. Show how a change affects the previous estimate. For each hazard offer enabled, frequency, severity and reset. Disabling an event preserves its prior slider positions. A disabled hazard contributes zero. Flag incompatible scenario rules before start.

## 5. Wireframe B • The daily city view

At a trial 1920 × 1080 layout, use a compact top status bar, a collapsible left tool rail, an approximately 360-pixel right inspector and a bottom context strip. Widths respond to interface scale. At small resolutions make the inspector a temporary drawer with a map focus button. Never put a confirmation under another scrolling panel.

| Tools | City viewport | Inspector |
| --- | --- | --- |
| **Build** | **Alderford** · Spring 12 · 08:58 · Paused | **East Gate** · Open |
| **Zones** | Residents 412 · Available 640 · Food 12 days | Two inspection bays |
| **Services** | Selected wagon highlighted beside the east wall | One bay blocked |
| **Trade** | Dotted route leads to riverside depot | Market closure in 2 min |
| **Council** | **Surface** · Above · Below · Section | **Inspect queue** |
| **History** | **Pause** · Play · Faster · Advance to event | **Follow wagon** · **Compare routes** |

**First session.** Open on the camp. Offer “Draw a road,” “Zone homes” and “Check food.” Each lesson can be dismissed or reopened. A player may plan the capital first. Show advice only when its preconditions exist. A village with dependable supplies never receives a fabricated starvation warning.

**Alerts.** Clicking “West Market has food for two days” centers the market and expands the identified cause. Nested links open the delayed grain, East Gate and staffing roster. Return restores the same warning. Group dependent bakery and inn shortages underneath it. Keep critical notices available until reviewed or resolved.

## 6. Wireframe C • Capital plan and road designer

| Project outline | Working map | Impact review |
| --- | --- | --- |
| **Capital plan · B** | Planned boulevard curves around protected oak | **Phase 1** · Unfunded |
| 1 · Ford and first homes | Solid line for existing path | Treasury 1,000 crowns |
| 2 · Quarry road | Dashed line for unreserved draft | Proposed hold 600 |
| 3 · Castle | Hatching for future avenue | Available after hold 400 |
| 4 · Bridge | **Plan A** · **Plan B** · **Overlay** | **Review rights** |
| **Save draft** | **Reserve selected land** | **Authorize phase 1** |

Authorizing the first phase cannot implicitly purchase the whole capital. Display any missing prerequisite and its cost. If an occupied house appears after drafting, show the affected stretch, current household and alternatives to acquire, reroute or defer. Preserve the rest of the plan.

### Cross-section editor

| Left edge | Left pitch | Westbound | Eastbound | Right pitch | Right edge |
| --- | --- | --- | --- | --- | --- |
| Walk | Stalls | Cart | Cart | Stalls | Walk |
| 2 m | 2 m | 3 m | 3 m | 2 m | 2 m |

**Lantern Street • 14 m total**  
Basic selects the market preset. Advanced exposes widths, surface and schedules. Designer exposes component ordering, locked edges, detailed cross-sections and utility reservations. Show a traveler-scale preview and a side profile with the current station highlighted. Offer keyboard controls for moving and resizing each component. Crossing curves or blocked entrances focus the offending station.

| Time preview | Allowed activity | What changes visibly |
| --- | --- | --- |
| 04:00 | Delivery window | Loading carts and porters |
| 09:00 | Pedestrian market | Stalls, pedestrians and diverted freight |
| 18:00 | Pack-down | Open safe sections as vendors leave |
| 20:00 | Entertainment | Tables, street musicians and lights |
| 23:00 | Cleaning | Maintenance crews and closed pitches |

Previewing the evening leaves the actual clock unchanged. Show a visible **Schedule preview** ribbon and a **Return to now** control. A simulated obstruction carries an explicit assumption label.

## 7. Wireframe D • The customs inspector

| Foreign caravan | Assessment | Follow the shipment |
| --- | --- | --- |
| **Copperdeep Tools** | 12 crates × 25 = 300 crowns | **Journey** · Copperdeep to Alderford |
| Owner · Copperdeep merchant | Gross import duty · 15 | Bridge guild · 2 paid |
| Custodian · Wagon crew | Treaty credit · 6 | City treasury · 9 paid |
| **View manifest** | **Net duty · 9 paid** | **Total fees · 11** |
| **Follow** · **Favorite** | **Treaty clause** · **Receipt** | **Show depot route** |

The player can stand beside the queue, follow the inspector or open the panel from the map. Payment proceeds automatically under the applicable policy. Opening the receipt never initiates a second payment. A treaty link opens the amendment effective at assessment. Provide a separate comparison with current terms.

After unloading, show twelve received, eight reserved for the shop and four available. After dispatch show eight with porters and four at the depot. At sale update title and show the actual price separately from the customs valuation. A merchant unable to pay sees lawful options, outstanding duty and the cause of the hold.

## 8. Additional inspector workflows

| Selection | First panel | Expand for detail | Action |
| --- | --- | --- | --- |
| Empty residential lot | Three interested households, no move-ins | Two cannot afford rent. One lacks an entrance. | Preview a walkway or inspect housing support |
| Dwarven forge | Missed order · staffed hours short | Borin's stair closed. Iron sufficient. | Inspect detour or add an entrance |
| Mana conduit | 37 requested · 30 delivered | Clinic 12, lift 15, lamps 3 of 10 | Preview storage, widening or alternative lamps |
| Favorite household | Current home, active members, recent milestone | Kinship, income, moves, property, inherited claims | Follow a member or choose family alerts |
| Governor | Authority and spending balance | Decisions, term, disputes, replacement conditions | Change mandate or appoint successor |
| Castle | Safe entrances and open rooms | Floor plan, supports, supplies, evacuation | Edit floor or tour on foot |
| Adventure party | Last known place, supplies, objective | Party roster, observed combat, risk, reports | Spectate or return to city |
| Protected tree | Age, health, capacity, attached homes | Growth, owners, ceremonies and historical maps | Inspect dependent structures |
| Public forge | Cash, losses, active commitments | Asking price, debts, contracts and staff | Compare purchase or sale terms |

A district comparison must separate surface, underground and canopy occupancy. Pick a visible floor, use a vertical cutaway or step through overlapping selections. Painting defaults to the active layer. Cross-layer edits require a preview listing all affected spaces.

## 9. Wireframe E • Archive and creator views

| Collections | Year 907 · Historical view | Evidence |
| --- | --- | --- |
| **People** · Families | **Vaelora** · Ruined hillside city | Witness · Sylvara |
| Buildings · Artifacts | Year 214 · Courier visits mill | Recollection recorded in 907 |
| Treaties · Voyages | Year 263 · Landslide | Earlier map survives |
| **Compare dates** | Year 907 · Stair rediscovered | **Show evidence** |
| **Return to live** | **World facts** · **Council knowledge** | **Create history book** |

Choose a date and perspective before revealing details. Indicate exact recording, reconstructed scene, period map or text only. Disable construction when viewing history. Require an available checkpoint before starting a branch. A family tree can traverse adoptive, biological or all documented links. A missing link is displayed as a gap.

**Book and video export.** Choose subjects, date range, camera, knowledge perspective, privacy, captions and attribution. Preview gaps, duration, missing dependencies and storage. Provide progress, cancel and recovery. Show the finished location after validation.

**Visual scenario workspace.** Dock a trigger catalog on the left, a visual rule canvas in the center and typed settings on the right. Provide an equivalent keyboard-driven ordered list. For The Last Ferry, select both banks, define food access, set 90 continuous days and attach the title award. Preview “An interruption restarts the count.” Test from day 89, inspect the firing history and return to the original draft. Validation selects the exact failing node.

## 10. Controls and accessibility

| Action | Proposed default | Equivalent option |
| --- | --- | --- |
| Pause or resume | Space | Time control bar |
| Back or cancel preview | Escape | Back button and Cancel |
| Straight, constant elevation, both | Shift, Ctrl, both together | Independent persistent locks |
| Terrain following and snapping | Alt and N | Construction toggles |
| Elevation and reset | Page Up, Page Down, Home | Height field and reset |
| Alternative route | Tab in route preview | Numbered alternatives |
| Undo and redo | Ctrl+Z and Ctrl+Y | History panel with consequence preview |
| Follow subject | F when a subject is selected | Inspector command |
| Return overhead | Escape from immersive view | Persistent return control |

Keep text entry and keyboard focus separate from construction shortcuts. Tab navigates controls outside active route preview. Allow remapping, duplicate-binding warnings, hold alternatives, camera-speed settings, reduced motion, independent sound levels and captions for actionable audio. Never require a drag, hover, color distinction or timed response as the only way to perform an essential action.

## 10.1. Asset and graphics review • Phase G

**UI16 • Observer Studio.** Begin with an internal design tool. Community access is a later scope decision. Use the game's own generator and preview materials so an approved cottage remains reproducible in the village. Keep authoring privileges separate from ordinary gameplay.

| Kit and settings | Interactive preview | Validation and comparison |
| --- | --- | --- |
| Human cottage · Northern | Orbit · Street · Overhead | Current seed and kit revision |
| Dimensions · Floors · Materials | Day · Dusk · Night | Footprint and entrance clearance |
| Lock door and footprint | Show contact points and bounds | Incompatible attachments |
| Reroll roof only | Compare two variants side by side | Triangle, texture and instance counts |
| Save preset · Revert | Switch distance and quality | Missing dependencies and export eligibility |

Rerolling one feature preserves locked choices. A conflict explains which feature cannot fit. Keep the last valid preview available. An asset edit creates a new draft revision and never rewrites a live building or an earlier historical appearance. Validate G04 materials, G05 cottages and G06 vegetation using the same camera presets.

**UI17 • Graphics and scene review.** Provide scalable shadows, view distance, foliage density, effects, resolution and interface scale. Keep administrative authority, routes, hazard visibility and business status understandable on reduced settings. Require a timed revert for display changes that could leave the screen unusable. Allow a clean screenshot and an optional development overlay showing frame time, active detail, asset queue and memory.

**G10 walkthrough.** Start above the windmill, identify the bridge and a marked cottage, descend to street height and compare the same entrance at dusk. Verify that a pale road preview remains readable over grass, cobble and water using outlines, icons and text. When local detail is loading, show a brief status and retain Return to planner. G11 repeats at city scale. G12 identifies unsupported options and any viewer-only restrictions before opening a world.

Use the ten approved concepts as visual references. Prioritize the farming village for G10, the mounted view for scale, Lantern Street for lighting and the road mockup for panel contrast. Use simple painted edges and clear typography. Reduce decorative clutter before shrinking controls.

## 11. Usability gates

1. A new player houses and feeds a household without spoken guidance. Record the first point of hesitation and elapsed active time.
2. A planner authorizes one phase of a capital and correctly predicts remaining funds. No other phase starts.
3. A player explains why the forge is late, then fixes access without buying extra iron.
4. A player locates the two recipients of eleven crowns and distinguishes eight reserved crates from four available ones.
5. A player finds an ancient event, distinguishes the witness date and returns to the current city without changing time.
6. Repeat core tasks at large text scale with audio muted, a keyboard-only alternative and a monochrome display. Record unreachable controls, clipping and lost context.

These mockups specify information and interaction. Final visual assets, screen dimensions, control bindings and task-time targets remain open to usability testing.
