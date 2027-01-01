# First Settlement review

The [player guide](../../Alder-Vale.md#first-settlement) explains the new starting path. AR–AY follow the proposed six, eight, eight, eight, eight, eight, eight and six work items. These are review units. Related items share changes and tests. Git history records individual changes and grouped commits.

**Present** means the code or documentation is in the tree. **Suite** indicates coverage by the related test suite, which includes opening every lesson. It does not certify every branch. **Sample** means a specific simulated flow or menu action ran. **Frame** means an opening screen was reviewed at 1280×720. All rows still need player acceptance. Open entries are unverified.

| Phase | Subject | Implementation | Automated | Gameplay | Visual |
| --- | --- | --- | --- | --- | --- |
| AR1 | Keep guide progress in the town save | Present | Suite | Sample | Open |
| AR2 | Distinguish skipping from completion | Present | Suite | Sample | Open |
| AR3 | Lead with Homesteaders and keep Quick Start | Present | Suite | Sample | Frame |
| AR4 | Pin a real camp member | Present | Suite | Sample | Frame |
| AR5 | Navigate all 40 chapters | Present | Suite | Sample | Frame |
| AR6 | Resume coaching in the saved town | Present | Suite | Sample | Open |
| AS1 | Departure roster | Present | Suite | Sample | Frame |
| AS2 | Five expedition scenarios | Present | Suite | Open | Open |
| AS3 | Eight peoples and mixed families | Present | Suite | Open | Open |
| AS4 | Skills, ages and dependants | Present | Suite | Open | Frame |
| AS5 | Carry weight and provisions | Present | Suite | Open | Frame |
| AS6 | Campsite survey | Present | Suite | Open | Frame |
| AS7 | First meal | Present | Suite | Sample | Open |
| AS8 | First watch and dawn | Present | Suite | Sample | Open |
| AT1 | Unloading and tents | Present | Suite | Sample | Open |
| AT2 | Permanent shelter | Present | Suite | Sample | Open |
| AT3 | Gardens and wild food | Present | Suite | Sample | Open |
| AT4 | Herd and hay | Present | Suite | Sample | Open |
| AT5 | Tools and clothing | Present | Suite | Sample | Open |
| AT6 | Hard frost reserves | Present | Suite | Sample | Open |
| AT7 | Stranded camp relief | Present | Suite | Open | Open |
| AT8 | Seasonal balance across starts | Partial | Sample | Open | Open |
| AU1 | Road connection | Present | Suite | Open | Open |
| AU2 | Family plots | Present | Suite | Open | Open |
| AU3 | Group move into housing | Present | Suite | Sample | Open |
| AU4 | Farm and shop staffing | Present | Suite | Open | Open |
| AU5 | Household meal supply | Present | Suite | Open | Open |
| AU6 | Journals and life stages | Present | Suite | Open | Open |
| AU7 | Wages and work | Present | Suite | Open | Open |
| AU8 | Crowding and ancestry | Present | Suite | Open | Open |
| AV1 | Upper floors | Present | Suite | Open | Open |
| AV2 | Schools and care | Present | Suite | Open | Open |
| AV3 | Enterprise ownership | Present | Suite | Open | Open |
| AV4 | Recreation and safety | Present | Suite | Open | Open |
| AV5 | Material production | Present | Suite | Open | Open |
| AV6 | Inventories and transport | Present | Suite | Open | Open |
| AV7 | Budget and debt | Present | Suite | Open | Open |
| AV8 | Supply recovery | Present | Suite | Open | Open |
| AW1 | Survey and map | Present | Suite | Open | Open |
| AW2 | Imports and riders | Present | Suite | Open | Open |
| AW3 | Diplomacy and trust | Partial | Suite | Open | Open |
| AW4 | Sponsored founding | Present | Suite | Open | Open |
| AW5 | Council elections | Present | Suite | Open | Open |
| AW6 | District extensions | Present | Suite | Open | Open |
| AW7 | Emergency preparedness and inheritance | Partial | Suite | Open | Open |
| AW8 | Legacy and descendants | Partial | Suite | Open | Open |
| AX1 | Clear first action and packed inventory | Present | Suite | Open | Frame |
| AX2 | Example visits and exact return | Present | Suite | Sample | Open |
| AX3 | Optional guide and F1 | Present | Suite | Sample | Open |
| AX4 | Planning, practice and Back | Present | Suite | Open | Open |
| AX5 | Read current guidance aloud | Present | Suite | Open | Open |
| AX6 | Founder story and memories | Partial | Suite | Sample | Frame |
| AX7 | Introduce controls by stage | Present | Suite | Open | Frame |
| AX8 | Recovery advice and links | Partial | Suite | Open | Frame |
| AY1 | Continuous camp opening | Present | Suite | Sample | Open |
| AY2 | Chapter reachability and menu hit tests | Present | Suite | Sample | Open |
| AY3 | Save continuity and examples | Present | Suite | Sample | Open |
| AY4 | Visual and accessibility review | Partial | Suite | Open | Frame |
| AY5 | Regression and release checks | Present | Suite | Sample | Open |
| AY6 | Roadmap, player guide and remaining review | Present | Document check | Open | Open |

## Evidence and open work

- AR and AX live in preview/src/ford/meadow/pioneers.rs, pioneers/guide.rs, pioneers/story.rs, home, access and bells. The save record lives in sim/src/meadow.rs. The guide stores the local founder ID, current chapter, two progress masks, fold and hide state. Read uses the local Windows voice on demand. Text remains visible. Verify speed, pronunciation and ducking by ear, and check high DPI, keyboard-only operation and non-English guidance.
- AS and AT use pioneers/camp.rs. Tests cover each founding people, each independent scenario and one uninterrupted camp simulation through the first ten objectives. Recheck difficult sites and independent winter survival in actual play. A hard-frost reserve covers one night. Passing this check does not predict the winter.
- AU and AV use pioneers/street.rs. Tests cover the chosen settler moving, resident history, earnings, housing, food routes, working examples and an upper floor. Check late arrival after camp empties. Missed lessons can remain open or be explicitly skipped.
- AW uses pioneers/realm.rs and the election date query in sim/src/meadow/politics.rs. The regional guide covers practical trust and shared repairs. Formal alliances and conflict in the separate Atlas, a full disaster campaign, and a multigeneration family chronicle remain open. The story reads current family links and available recorded memories. A first purchase, first business or retirement needs independent event evidence before it can be described as such.
- AX introduces tools in stages through the chapter list. Every ordinary control remains available. Recovery links and live shortage checks are advisory. A full set of interactive failure drills for failed harvests, defaulted orders, unemployment and unaffordable expansion remains open.
- AY still needs one sustained, unassisted 40-chapter run, including the rare long-term outcomes. Review how often the player must wait, how well the card fits different layouts and which lessons need more specific instructions. Keep AQ performance endurance separate.
