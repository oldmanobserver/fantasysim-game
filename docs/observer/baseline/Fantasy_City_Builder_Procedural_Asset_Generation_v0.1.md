# Procedural Asset Generation Design Document

**Fantasy Observer  |  A Fantasy City Builder • v0.1 • December 18, 2026**  
GDD Review 46, TDD revision 2, DA06, SIM13, UI16–17 and the Art Direction Document govern this proposal. All quantities are design trials. No generator or asset editor has been implemented.

## 1. What a successful generator produces

A player should be able to identify the house by the mill from its roof, walk to its garden entrance, change the roof, save, and return a century later to see the same addition recorded in its history. That single journey tests variety, placement, physical continuity, storage and visual quality.

The Rust simulation in Observer Engine owns land, entrances, supports, room connections, legal rights, material use and construction state. The wgpu renderer displays an approved result. An asset may appear at different levels of detail on different devices. Its legal and physical behavior remains constant.

| Asset class | Generate | Curate or approve by hand |
| --- | --- | --- |
| Buildings and fortifications | Layout candidates, structural bays, roofs, trim, growth and ruin states | Silhouette families, special corners, historic motifs and landmark shapes |
| Terrain and vegetation | Regional forms, scatter, tree variations, root clearances, crop rows | Tree species profiles, leaf clusters, painted ground materials |
| Materials | Grain, color masks, stone courses, wear and seasonal layers | Palettes, edge treatment, brush patterns and example swatches |
| People and creatures | Compatible proportions, clothing combinations, colors, age and inherited appearance | Base anatomy, skeletons, key poses, gait and expressions |
| Vehicles and furnishings | Widths, repeated bays, loads, fittings and patterns | Moving joints, wheel hubs, sails, attachment points and interaction poses |

Procedural generation is an art production method. The approved images serve as references. They do not supply usable meshes, rigs, floor plans or unseen surfaces.

## 2. Recipe and ownership

| Ingredient | Rule | Reason |
| --- | --- | --- |
| Identity | Persist subject, world branch and effective revision. | A newly built replica cannot overwrite its predecessor. |
| Definition | Pin kit, generator, source material, curated dependencies and their versions. | Old worlds must retain the same architectural language. |
| Context | Capture climate, local style, period, construction budget, craft knowledge and available materials at approval. | A later technological change cannot remodel occupied houses automatically. |
| Site | Store usable boundary, access edge, grade, floor envelopes, easements, support volumes and protected features. | Identical-looking lots may allow different structures. |
| Variation | Give structure, roof, materials, props and foliage independent random sequences tied to stable identities. | Changing a flower box cannot alter a chimney or the next election. |
| Locks | Store explicit choices and the authored override, including its date and authority. | An editor can preserve a door, tree or facade while changing another part. |
| Functional result | Retain measured outline, entrances, contacts, connections, clearances, supports and service points. | The headless simulation can validate the entire route. |
| Appearance | Keep selected module IDs, paint regions, aging and significant alterations. | A replay can distinguish original construction from later repairs. |
| Derived detail | Rebuild visible meshes, atlases, seasonal accents and device buffers as required. | Cache eviction changes memory use alone. |

**Component agreement.** Each part declares scale, pivot, attachment surface, facing, allowable mates, occupied space, clearance space, approved stretch directions, material regions and allowed detail substitutes. A door owns its approach and swing volume. A chimney reserves its roof penetration. Decorative attachments yield first in conflicts.

## 3. Generation sequence

1. **Survey.** Intersect the site with buildable volumes and rights. Exclude protected tree roots, access easements, bridge clearances and mandatory utility lanes. Distinguish a known obstacle from an unsurveyed zone.
2. **Fit the functional plan.** Select a compatible building family. Place entrances and required activity spaces first. Connect rooms, stairs and deliveries. Establish support and evacuation paths. Produce a priceable structure before choosing decorative details.
3. **Choose a silhouette.** Fit a roof, towers, porch and service projections. Check lot lines, headroom, daylight rules and neighboring silhouettes. Observe player locks.
4. **Assemble surfaces.** Align masonry courses, beams, windows and corner caps. Adapt the number of bays before stretching a standard component. Align texture direction with the piece.
5. **Dress occupied spaces.** Place furnishings, signs and goods at legal anchors. Reserve service positions, movement corridors and sight lines. A displayed basket does not create a second inventory item.
6. **Validate and quote.** Show accepted shape, rejected alternatives, estimated materials, labor, demolition and uncertainty. Confirm current rights and affected revisions before funding. Never consume resources because a preview was opened.
7. **Construct and reveal.** Use the same plan for foundations, frame and completion. Recheck reachable doors at opening. Record a new appearance revision when occupied work changes.
8. **Stream and inspect.** Prioritize a coarse silhouette and valid ground contact. Publish detailed geometry only if branch, subject, recipe and terrain revisions still match. Discard stale output.

Use a bounded search. As a starting trial, attempt up to eight legal massing candidates per family. Relax decorative preferences first, then offer a compatible alternate family. Never weaken access, protected land or structural constraints. Distinguish “no fit found within search budget” from “prohibited by charter.”

## 4. Worked asset • The red cottage at the fork

**Test fixture.** A 12 m by 18 m plot faces south, with a public footpath on the south edge. A mature tree occupies the northeast garden. Reserve a west service passage. Place an 8 m by 9 m house with a porch projecting 1.2 m into a 4 m front setback where the local charter allows it. This leaves 2.8 m between porch and frontage. Confirm the actual root volume before accepting the fit.

| Feature | First choice | Permitted variation | Block or repair |
| --- | --- | --- | --- |
| Foundation | Pale local stone | Step the rear plinth on a gentle slope | Regrade with approval or reject exposed support |
| Front | Four nominal 2 m bays | Door in second bay, shutters and one flower box | Avoid window overlap with porch roof |
| Roof | Russet gable with one short dormer | Alternate ridge cap or offset dormer | Move dormer before moving locked chimney |
| Interior | Hearth on east wall, stair at rear | Furniture follows available sockets | Preserve a path to door and stair |
| Garden | Vegetables and low fence | Flowers near dry edges | Keep the service lane and tree exclusion area clear |
| Address | One dwelling with garden entrance | Add a workshop after approval | Workshop requires its own permitted use and delivery access |

**Controlled variation exercise.** For a twelve-house row, try three footprint families, two roof families and two porch arrangements. Exclude incompatible combinations. Compare the houses from town height before adding material variation. Avoid identical adjacent hero facades where a legal alternative exists. If only one kit fits, tolerate repetition and report the limitation. Neighborhood checks use stable plot order and cannot alter an existing neighbor.

**Life history.** At founding, retain the red roof and stone plinth. In year 18, add a legal rear workroom after validating roots and the passage. In year 44, replace one damaged slope with darker tiles. At year 160, retrieve the year-18 plan and show the unrepaired roof. If its exact appearance cannot be reproduced, label the reconstruction and preserve known dimensions and ownership.

## 5. Generator families

### 5.1 Architecture by culture

| Family | Structural vocabulary | Accent and variation | Required validation |
| --- | --- | --- | --- |
| Alderford | Steep gables, oak braces, plaster bays, masonry plinths | Warm shingles, occasional thatch, shutters, flower boxes | Threshold meets street. Braces terminate on sound contacts. |
| Copperdeep | Chamfered pillars, deep arches, broad stairs, copper lift frames | Hammered bands, inset runes, small furnaces | Freight headroom, lift landing, ventilation and independent exit |
| Elven canopy | Fork-mounted galleries, swept leaf roofs, curved rails | Gold civic trim, hanging blossoms, planted shade | Growth allowance, branch capacity, supported landing and continuity |
| Greywatch | Wall bays, corners, flanking towers, keep, gatehouse | Local quarry stone, banners, dated repair courses | Gates open freely, parapets connect, evacuation survives one closure |

For mixed commissions, choose one structural family and add compatible craft traditions by slot. A dwarven foundation may support a human shop with elven planting. Culture influences the offer. Legal residence and employment are separate simulation decisions. Further families require a profile and approved examples before joining the production kit.

### 5.2 Terrain, roads and vegetation

- **Ground.** Build macro relief before defining stream beds, farmable terraces and roads. Share boundary samples across neighboring regions. Use local volume geometry for caves. A cut maps to one excavation ledger entry even when it spans cells.
- **Roads.** Sample one alignment and width profile for paving, rails, drainage and shoulder dressing. Clip repeated pieces at junctions. Reserve gate sweep and building entrances before placing signs, lights or stalls. Preserve the original path when formally adopting a shortcut.
- **Water.** Allocate visible flow direction and foam from the same river reaches used by travel. Decorative wave motion cannot change navigation depth. Anchor bridge piers to stable sites and validate channel clearance.
- **Trees.** Grow a trunk and major scaffold from species, age and site constraints. Place secondary branches and clustered leaves by space and light. A named support tree keeps branch attachment IDs. Recheck loads when actual growth changes support geometry. Wind is cosmetic.
- **Fields.** Fit rows to the cultivated boundary with a gate and turning area. Display actual crop stages and harvested patches. Distant foliage may merge into color masses while field borders remain visible.

### 5.3 Materials and aging

For stone, establish courses and unequal block widths, vary base hue by block, paint wear on prominent edges and reserve darker crevices for mortar. Align corners across adjoining pieces. For timber, run grain along beams, localize end grain and add painted contact shading at joints. On roofs, stagger rows without allowing a texture seam to cut through a dormer.

Bake reusable painted details during asset preparation. At runtime vary tint and local masks for dampness, soot, repair and season. Keep strong sun direction out of baked color. Compare the same piece rotated in four directions under changing light. For ruins, remove or fracture only parts allowed by recorded damage. A collapse that creates a route requires a simulation change.

### 5.4 Citizens, transport and working objects

Start from a curated rig per compatible body family. Limit generated proportions to ranges demonstrated by walking, carrying, sitting and mounting. Fit garments to attachment regions and test the worst supported body combinations. Inherit selected traits with variation. Preserve visual identity through age stages and changes of clothing. A profession may change the equipment a person carries.

A cart declares axle width, hitch, wheel contact and team clearance. Generate load appearance from actual custody and capacity. A vessel retains its hull identity through changes of paint, owner and sail. Cargo lifts, drawbridges and mill wheels have explicit moving envelopes. In a demonstration, animation can run in preview mode. In a live settlement, animation follows operating state.

## 6. Observer Studio and storage

**Internal workflow.** Select kit and site. Choose a seed and three comparison variants. Lock the door, reroll the roof and switch between planning, pedestrian and mounted cameras. Inspect occupied space and surface intersections. Compare noon, dusk and reduced lighting. Save a new preset revision with provenance and dependency information. A published world keeps its original revision. Public authoring access is a later product decision.

**Cost controls.** Use a shared library for repeatable parts and a small set of paint families. At distance combine decorative details while preserving the primary profile. Measure visible instances, unique variants, generated bytes, upload latency and cache misses before choosing mesh limits. Start with whole buildings in the far view and elevate detail only near the player. Avoid generating unseen interiors solely to display a skyline.

**Compatibility.** A new generator revision requires migration fixtures for old recipes. Retain a compatible generator, a preserved representation or a reviewed migration. Reject missing functional dependencies before loading the affected branch. Substitute a missing decorative flower box only with disclosure. Save/export permissions must cover curated parts as well as generated outputs.

## 7. Phase G acceptance matrix

| Gate | Exercise | Evidence or action |
| --- | --- | --- |
| G01–G03 | Cross terrain seams at street height and change light direction. | Record visible seams, floating ground contacts and misplaced river edges. |
| G04 | Tile three materials across a large surface and inspect at four orientations. | Reject distracting seams, repeated unique stains and baked sun direction. |
| G05 | Produce the cottage row, lock an entrance and reroll one feature. | Record rejected seeds, fallback frequency and any changed structural anchors. |
| G06–G07 | Place a fence, route and bridge through sloped farmland. | Show safe connection, vegetation exclusions and a continuous usable lane. |
| G08–G09 | Walk two body profiles and one animal across the lane at dusk. | Check foot contact, clipping, silhouette and readable ground. |
| G10 | Run the Art Direction Document page 13 route twice, including a cold reload. | Preserve the marked home, doors, support, lighting cues and saved choices. |
| G11 | Repeat the district while varying kit diversity independently of resident count. | Profile the first frame-time or memory limit and repeat after mitigation. |
| G12 | Import a supported fixture on the browser trial host. | Report any omitted detail, failed dependency, storage constraint or identity mismatch. |

**Blocking defects** include changed legal geometry on reload, a double-counted asset, a visually open yet unusable gate, a missing mandatory dependency or a structural change caused by rendering quality. Cosmetic repetition is tracked separately. Use one small reproducible fixture per failure and preserve only the captures necessary to explain it.
