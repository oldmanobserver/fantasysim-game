# Data Architecture Document

**Fantasy Observer  |  A Fantasy City Builder  •  v0.1  •  December 18, 2026**  
Design baseline • GDD v0.2 Review 46 and TDD v0.1 revision 2. Trial values require validation.

**Approved direction • Review 46**  |  Observer Engine uses Rust and wgpu. Windows desktop first. Phase G tests the procedural asset pipeline and stylized, hand-painted fantasy look before the first playable village. Browser delivery through WebAssembly and WebGPU depends on G12. This revision covers design only.

**01 of 04  /  DAD**  
Use this document to decide which facts must survive a camera change, a sale, a succession, a save or a thousand-year jump. It defines a logical data model. Physical tables, storage libraries and engine components remain open.

## 1. The questions the data must answer

| Question | Follow these records | Point of failure to prevent |
| --- | --- | --- |
| Who lived over this market in year 412? | Building → Unit → Occupancy → Household → dated Membership | Showing the current family at an old address |
| Why did a merchant pay nine crowns? | Entry → Assessment → Treaty revision → Receipt → Postings | Applying today's tariff to yesterday's payment |
| Can the dwarves excavate here? | Volume → Rights → Effective permit → Support and deposit | Treating surface ownership as mining authority |
| Who first carried the lantern? | Artifact → Custody → Fact → Evidence | Assigning an undocumented owner to fill a gap |
| Why did the bakery stop? | Production → Input order → Journey → Link → Closure | Confusing a late cart with insufficient grain |
| Did the council know the pass had fallen? | Observation → Transmission → Receipt of knowledge → Effective access | Revealing a distant discovery before the courier arrives |

## 2. Shared data contract

Every durable subject receives an origin namespace and a never-reused number. Every revision identifies the subject, branch, effective interval, recording instant, issuing authority, commit sequence and cause when known. Names, addresses and runtime handles may change. No historical link relies on one of those values alone.

| Concept | Representation | Constraint |
| --- | --- | --- |
| World time | Signed 64-bit whole seconds from world epoch plus ordered commit sequence | 360 days per year, 24 hours per day. Paused commands share time and differ by sequence. |
| Dated relationship | Start included, end excluded. Open end means still active. | An unknown start is explicitly unknown. It never means the beginning of time. |
| Knowledge | Occurrence, observation, receipt and loss-of-access dates | Different recipients can hold contradictory accounts. |
| Position | Region plus local east, north and height in integer millimeters | One canonical wrapped position. Camera-origin changes leave this untouched. |
| Quantities | Integer minor currency units or commodity-specific fixed increments with unit and residual | Distinguish mass, items, capacity and packaging. Never total incompatible units. |
| Reference | Durable ID plus revision when historical terms matter | Required references resolve in the branch or its ancestors at the fork cutoff. |
| Uncertainty | Known, estimated range, disputed, unknown or withheld | Zero is a known value. Withheld fields cannot influence visible counts. |
| Definition | Content namespace, key, revision, source package | Preserve the meaning of old transactions when current balancing changes. |

**Retention key.** P means permanent historical identity or interval. S means required for a playable snapshot and any retained checkpoint. J means detailed operational journal until reconciled and summarized. V means optional visual material. D means rebuildable view. A live record can have several retention classes. For example, an office appointment is permanent while the officeholder's next meeting timer belongs to the current snapshot.

## 3. Relationship map

```mermaid
erDiagram
    PERSON ||--o{ MEMBERSHIP : joins
    HOUSEHOLD ||--o{ MEMBERSHIP : includes
    HOUSEHOLD ||--o{ OCCUPANCY : occupies
    UNIT ||--o{ OCCUPANCY : hosts
    BUILDING ||--o{ UNIT : contains
    PERSON ||--o{ EMPLOYMENT : accepts
    BUSINESS ||--o{ EMPLOYMENT : offers
    BUSINESS ||--o{ PREMISES : uses
    UNIT ||--o{ PREMISES : hosts
    BUILDING ||--o{ TITLE : carries
    PARTY ||--o{ TITLE : holds
```

Party here means a legal actor such as a person, cooperative, government or guild. An adventuring group has its own expedition identity and becomes a legal actor only when recognized as one. The diagram shows the building subset of titles. Land, mineral rights, businesses and ships can be held separately. Multiple nonoverlapping occupants are represented by intervals on the same unit.

## 4. Record catalog

Each row describes a family of related records. The owner authorizes changes. Consumers receive dated facts and cannot silently edit another owner's records.

### DA01 • World and environment

| Record | Core attributes and relationships | Owner and retention |
| --- | --- | --- |
| World, branch, checkpoint | Origin, parent boundary, generator and rules revisions, seed streams, calendar, active manifest | Persistence P/S |
| Region, cell, layer | Bounds, wrap neighbor, height and volume references, geometry revision, dependencies | World S. Major landscape changes P |
| Terrain cut, deposit, survey | Volume, grade, quantity, accessible amount, survey source, uncertainty, recovered batches | World S/J. Discoveries P |
| Water body, flow connection | Catchment, storage, capacity, incoming transfer, quality mass, outlet, current and draft | Environment S/J |
| Weather zone, hazard | Seasonal fields, enabled causes, severity, exposure, forecast, impact and response | Environment S. Major incidents P |
| Habitat, stand, individual tree | Species mix, cohort counts, biomass, maturity, health, anchor loads, named identity, protection | Ecology S. Named trees P |
| Creature, lair, population | Species, home, territory, status, migration, reproduction, diplomatic party if recognized | Ecology S. Significant individuals P |

### DA02 • Land, infrastructure and projects

| Record | Core attributes and relationships | Owner and retention |
| --- | --- | --- |
| Territory, district, jurisdiction | Government, bounded volume, layer, effective dates, priority and charter | Governance P/S |
| Parcel, zone, policy | Boundary, use by floor, community group revision, density envelope, exceptions, effective date | Planning S. Boundary changes P |
| Title, permit, easement | Subject, actor, right, share, geographic scope, obligations, term, granting act | Governance P |
| Building, room, unit, entrance | Footprint, floors, support, use, capacity, address aliases, access profile and condition | Construction P/S |
| Road, segment, station, movement | Alignment, parent intervals, cross-section, clearance, surface, modes, restrictions and successor links | Mobility S. Significant alignments P |
| Junction, gate, berth, portal | Endpoints, operating windows, queue policy, handlers, obstruction, inspection bays | Mobility S/J. Named facility P |
| Anchor, utility node and link | Source, demand, capacity, storage, supported objects, losses, priority and outage state | Services S/J |
| Blueprint, plan, phase, task | Local template IDs, locked features, dependencies, quoted revisions, approved ceiling, holds, work and delivered lots | Construction S. Completed landmarks P |

A parcel split retires the former boundary and creates successor relationships. Record which unit, right, address and route interval moved to which successor. A restored medieval gate keeps its identity if the physical work is continuous. A replica links to the lost gate through a separate identity.

### DA03 • People and institutions

| Record | Core attributes and relationships | Owner and retention |
| --- | --- | --- |
| Person, life episode | Birth, vital state, death or revival, culture, lineage, appearance basis, aptitude, legal status | Population P/S |
| Kinship and household membership | Two people and relation type, or person and household, start, end, source and dispute | Population P |
| Occupancy and premises | Household or business, unit, capacity share, lease, physical arrival, departure, temporary status | Population or commerce P |
| Activity, need, skill, employment | Actor, goal, place, due time, commitment, experience, employer, shift, pay, absence reason | Population S/J. Career milestones P |
| Office, institution, mandate | Government, office, incumbent, powers, bounds, cap, term, successor | Governance P/S |
| Relationship and testimony | Subjects, witnessed event, sentiment, transmission, later reconciliation | Population S. Significant evidence P |
| Estate, beneficiary, claim | Decedent, protected assets, caretakers, revival deadline, disputed share, settlement decision | Governance P/S |
| Expedition, encounter, command | Members, contract, orders, positions, supplies, threat, pending actions, random occurrence counters | Expedition S. Outcomes P |
| Technique, observation, institution study | Source, prerequisites, skill, contributor, recipient, evidence, adoption, rediscovery | Knowledge P/S |

Count a resident from one primary residence interval at an instant, even while traveling. Track temporary accommodation without duplicating the home count. Parentage permits adoption and recorded claims independent of biological descent. Reject a cycle in a confirmed ancestry graph. Preserve a conflicting legend separately.

### DA04 • Goods, money and travel

| Record | Core attributes and relationships | Owner and retention |
| --- | --- | --- |
| Business and enterprise stake | Legal actor, premises, owners and shares, employees, assets, liabilities, terms | Commerce P/S |
| Lot, split, transformation | Commodity, increment, quantity, origin, grade, parent lots, current title, custodian, location | Commerce S/J. Protected provenance P |
| Reservation and order | Beneficiary, lot or capacity, amount, expiry, delivery terms, status, release reason | Commerce S/J |
| Journey, leg, booking, queue | Subject, route revisions, progress, next boundary, admission, bay, waiting age, remaining service | Mobility S/J |
| Vehicle and vessel | Name history, title, capacity, clearance, crew, home port, voyages, wreck and salvage | Mobility P/S |
| Treaty, tariff, concession | Parties, signed revision, qualifying goods, rates, exemptions, revenue recipient and validity | Governance P |
| Entry and assessment | Jurisdiction, entry episode, taxable consignment, levy, valuation, rate source, rebate, amount, status | Finance S/J. Protected entries P |
| Account, posting, receipt | Account holder, currency, quantity, transaction group, settlement time, request identity, linked adjustment | Finance S/J. Retain balances, obligations and protected transfers |
| Credit and contract | Parties, principal, payment dates, terms, collateral, arrears and settlement | Finance S. Significant agreements P |

### DA05 • Archives and creator content

| Record | Required links | Owner and retention |
| --- | --- | --- |
| Fact, participant, evidence | Occurrence, place, subject roles, cause, witness, account, certainty, transmission | Archive P for durable facts |
| Artifact, exhibition | Original item or batch, provenance, custodian, owner, authentication, display unit, condition | Archive P/S |
| Scenario, rule and firing | Definition revision, stable node, scope, interval identity, trigger, pending timer, action request | Scenario S/J |
| Favorite and annotation | Player profile, subject, branch, alert preferences, authorship, visibility, export consent | Profile S. Protected notes P |
| Recording and coverage | Subjects, date span, capture quality, dependencies, optional block references and gap flags | Archive V. Coverage metadata S |
| Package and definition manifest | Creator, dependency versions, permissions, required references, integrity checks and compatibility status | Persistence S |
| Search index and map overlay | Source revisions, perspective, selected interval, query and results | Read model D |

### DA06 • Generated assets, identity and compatibility

| Record | Minimum durable information | Retention |
| --- | --- | --- |
| Generator and kit | Stable key, revision, dependencies, versioned component sockets, units, permitted material slots, source attribution and redistribution terms | Keep definitions required by saves and protected records. |
| Asset recipe | Subject, generator revision, root seed, feature seeds, style, dimensions, palette, selected parts and locked overrides | S. Retain P for significant historical versions. |
| Functional geometry | Footprint, entrance IDs, room connections, clearance, support points and bounds with effective dates | S. Preserve dated property and access changes for history. |
| Appearance change | Subject, effective date, cause, affected components and prior revision | P for historical changes such as a new wing, fire or restoration. |
| Baked fallback | Linked recipe, preserved shape or appearance, dependency permissions and compatibility status | Keep while required for a supported prior appearance. |
| Render cache | Recipe fingerprint, detail tier, material profile and derived mesh or texture | D. Device handles, GPU buffers and presentation origin never enter saves. |
| Visual test fixture | Scenario seed, camera path, time, lighting, graphics profile, hardware, expected landmarks and capture references | Development evidence outside the player save. |

**Three separate identities.** The cottage belongs to the world. Its roof variant belongs to the recipe revision. Its visible mesh belongs to a disposable cache. Changing a shader or clearing a cache leaves the title and tenancy unchanged. Changing the roof in an approved renovation starts a dated appearance interval. Adding a floor also requires structural revalidation.

**Portable data.** Export recipe dependencies and any permitted fallback needed for the chosen historical period. A missing optional flower box may be substituted with disclosure. Missing critical shape data blocks affected placement or an incompatible load. Maintain stable seeds and chosen components across native and browser hosts. Record platform-specific quality reductions outside the world state.

**Phase G check.** In G05 lock the entrance, change only the roof and confirm stable choices elsewhere. In G10 clear derived caches and revisit the house. In G11 repeat the same kit across districts with independent titles. In G12 compare a supported import using the same physical anchors. Preserve historical data even where a browser can display only reduced detail.

## 5. Lifecycle and integrity

| Transition | Commit together | Keep after completion |
| --- | --- | --- |
| Founding | Camp, roster, affiliations, budget, stock, claims and founding fact | Original map and family links |
| Move | Destination capacity, old release, household and resident count change on arrival | Both address intervals and reasons |
| Succession | End old tenure, activate lawful successor, transfer authority, preserve institution | Former signatory and all surviving obligations |
| Sale | End old title, start new title, settle consideration and reassigned debt | Both titles, terms, unaffected tenants and business identity |
| Revival or inheritance | Resolve the pending estate once and close competing option | Same personal identity and recorded life episode |
| Destruction | End physical use, displace occupants, suspend access, create salvage rights | Former address, identity, historical transactions and remains |

### East Gate • one transaction across four owners

For one merchant entering with twelve crates, mobility owns queue position. Governance resolves the treaty. Commerce identifies the manifest and current custodian. Finance posts the charge. One coordinator commits each boundary. An inspection does not sell the cargo.

| Boundary | Durable state immediately afterward | Duplicate prevention |
| --- | --- | --- |
| Approach | Guild bridge receipt for two crowns | Reuse the existing crossing reference on retry |
| Inspection | Manifest of 12 × 25, 5% duty, 40% treaty credit, nine due | Preserve assessed terms even if later amended |
| Payment | Merchant pays nine, city receives nine, assessment settled | One payable assessment per entry, levy and consignment |
| Unloading | Twelve received at depot. Eight reserved for shop. Four free. | Parent lot cannot remain available after split |
| Delivery | Eight at shop and four at depot | Record title change separately from custody |

Keep the settlement fact or a compact settled marker for as long as a retry remains possible. Once routine detail expires, preserve reconciled totals and any protected receipt. A historical panel must indicate when the original invoice has been summarized.

## 6. Storage, search and migration

Persist world, branch, commit boundary and content dependencies in a single published manifest. Candidate storage consists of a transactional catalog and immutable blocks for terrain, recordings and large tables. Keep addressable primary data separate from disposable engine objects. For an export include the transitive closure of required references and the selected branch only.

| Index | Query | Update boundary |
| --- | --- | --- |
| Spatial volume and altitude | Who owns the space beneath this tree? | Subdivision, transfer, terrain edit |
| Subject and effective time | Who occupied this building on a given day? | Opening or closing an interval |
| Parent and child, both directions | Does the miner descend from a founder? | New or corrected relationship |
| Journey by active link | Who is affected by a closure? | Booking, reroute, departure |
| Order and lot custody | Which goods are delayed? | Reserve, split, receive, release |
| Evidence by perspective and date | What did the council know? | Transmission, testimony, loss of access |

**Archive policy.** Keep named people, records of ancestry, title, occupancy, major infrastructure and significant events permanently. Group routine movement and sales by place and period after reconciliation. A pin protects surviving evidence. It cannot recreate discarded poses. Estimate required bytes per simulated year before a jump. Insufficient storage stops advancement before mandatory records would be lost.

**Recovery sequence.** Choose the last verified manifest. Resolve dependencies and validate required blocks. Apply only complete journal groups after its boundary for the intended recovery target. Rebuild disposable indexes. Compare counts, balances, legal shares, quantities and outstanding timers. If migration fails, keep the old world loadable. Never overwrite the only copy during conversion.

## 7. Data acceptance gates

- **DA-A** • Split a market building into two units, change an owner and query both dates. Existing tenant and business histories must remain intact.
- **DA-B** • Branch before a birth. New records in either branch have distinct identities. The earlier branch cannot reveal the later child.
- **DA-C** • Reload the paid wagon before admission. Reconcile two beneficiaries, eleven crowns total fees and twelve crates after delivery.
- **DA-D** • Discard all derived indexes. Rebuild from durable records and compare dated occupancy, genealogy, tariff and jurisdiction queries.
- **DA-E** • Remove an optional recording and then a required terrain block in separate copies. Only the latter blocks the affected world revision.
- **DA-F** • Trace a lantern from the first witnessed use to museum display after a thousand years. Unknown earlier owners remain unknown.

**Handoff.** The Simulation Design Document defines transition order. The Interface Design Document defines how incomplete evidence appears. Roadmap tasks A01–A04 establish the minimum working subset. Physical column layouts and partition sizes require a measured workload.
