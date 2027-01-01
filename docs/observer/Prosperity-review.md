# Prosperity & Trade | Financial clarity review

## Decision

Keep the economic rules unchanged. Show the timing of settlements, actual sources of income and whether recent earnings cover recurring expenses. A loss after an expansion, a quiet day between matches and a prolonged shortage of income call for different responses.

The player's two screenshots at 10% tax and 100% service funding show 98 settled homes and 69 businesses on Day 4, rising to 188 and 135 by Day 10. Net income moved from -60 to +435. This supports showing the gap between live and settled homes. It does not establish what share of the increase came from licenses. The report contained no playable save. These trials use comparable new towns.

## Evidence from live play

Seed 46, one crown per monetary unit. Figures below describe the last midnight settlement. Each village variant starts from the same street, one school, one clinic and seven staffed institutions once developed. Policies default to 10% tax and 100% funding. The district and two-level load tests use different layouts.

| Trial | Day | Residents | Daily income | Expenses | Net | Interpretation |
|---|---:|---:|---:|---:|---:|---|
| Basic village | 4 | 78 | 75 | 76 | -1 | No license money yet |
| Basic village | 10 | 79 | 85 | 76 | +9 | Eight crowns in licenses |
| Basic village | 90 | 91 | 106 | 76 | +30 | Last 30 days +1,009 |
| Smaller village | 20 | 43 | 63 | 76 | -13 | Same service mix is expensive for 15 homes |
| Gradual growth | 20 | 100 | 103 | 76 | +27 | 32 homes |
| Extra farmland | 20 | 80 | 92 | 76 | +16 | A small gain on this day |
| Extra industry | 20 | 80 | 100 | 76 | +24 | Only one crown from industrial taxes |
| Exports disabled | 20 | 80 | 73 | 76 | -3 | Operating loss of 195 across the live interval |
| Regional markets and hiring | 20 | 80 | 166 | 76 | +90 | Two settings changed together |
| University added | 20 | 80 | 91 | 130 | -39 | Visitor fees still 10, same as basic |
| Tax reduced to 5% | 20 | 80 | 58 | 76 | -18 | Income below costs throughout the live run |
| Service funding at 75% | 20 | 80 | 85 | 48 | +37 | Check coverage before applying cuts |
| Tax returned from 30% to 10% on Day 10 | 20 | 80 | 83 | 76 | +7 | Home receipts recovered from zero |
| One district | 14 | 299 | 216 | 196 | +20 | Weekly result +388 |
| Rapid expansion | 10 | 540 | 389 | 285 | +104 | 171 settled homes, 43 businesses |
| Two rows of streets | 14 | 583 | 417 | 301 | +116 | Weekly result +1,272 |
| Expanded at 20% | 30 | 400 | 569 | 245 | +324 | Layout has 43 firms |
| Expanded at 30% | 40 | 656 | 300 | 315 | -15 | Residential taxes zero, last seven days -305 |
| Four rows | 3 | 1,146 | 1,081 | 407 | +674 | Early sample only |
| Nine rows | 3 | 2,556 | 2,415 | 674 | +1,741 | Early sample only |
| Two-level stress fixture | 3 | 7,707 | 5,059 | 1,910 | +3,149 | Load and reconciliation check, legacy fixture |

### Sports

The matched Skyball village recorded 7,838 crowns from events on 13 settlement days through Day 90. Day 20 lost 17 and Day 30 earned 604 including 620 from events. Over the live interval, income minus expenses came to 7,656 with the arena and 2,229 without it. The difference of 5,427 includes indirect effects. The arena town ended with 4,627 more cash after the 800 construction difference. Review full weeks before concluding a venue is losing money. One layout cannot establish the return in other towns.

### Comparisons against the proposed ranges

The 91-resident village averaged 33.6 per day over its last month, within the preliminary 15–40 reference. The 299-resident and 583-resident towns averaged about 55 and 182 per day over the last week, below the preliminary 100–250 and 250–600 references. Both were only two weeks old. The rapid layout had relatively few businesses for its population. The higher-tax, 400-person town exceeded the 250 upper reference on Day 30. None of these ranges is a design requirement.

A surplus can conceal household pressure. In the separate 581-resident fixed layout at projected Day 365, 30% tax yielded +687 for one day with 156 households under strain. At 10%, the same layout returned +255 with no hardship. Regional markets plus hiring at 10% returned +1,062 with no hardship. Investigate high returns and household solvency together before expanding revenue.

## Validation method

Run from the game repository with the sibling items fixtures available.

```powershell
cargo test --locked -p observer-sim --lib prosperity_ -- --nocapture
cargo test --locked -p observer-sim --lib clarity_ -- --ignored --nocapture --test-threads=1
cargo test --locked -p observer-preview --lib treasury_capture -- --ignored
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
```

The first suite includes seven layouts at four policy combinations and three checkpoints. Compare the 84 rows and two village readings against the pre-UI run, excluding test timing and output order. The controlled trials check financial validity, income, costs including interest, net and unchanged world state after report queries. PT rows give scenario, mode, day, people, settled homes, businesses, tax, funding, cash, income, expenses, net, weekly and monthly trends, arrears, hardship, licenses, events, tourism, exchange, industrial tax and home tax. LIVE totals cover only the days advanced after fixture setup. A Day 1 sample can precede any accounts.

Live runs advance every simulation tick, through Day 90 for the basic and sports cases, Day 20 for most village variants, Days 30 and 40 for the policy cases and shorter periods for large layouts. Subsequent checkpoints through Day 730 use Ledger projections on the existing streets. They omit future matches, demographic growth and new tax pressure. Use these to check accounting and sustained fixed costs. Do not infer live sporting returns from projections. The stacked fixture uses the existing stress map and crosses 5,000 before its sampled midnight.

The optional GPU check writes seven pages at 1280x720, 1920x1080 and 3840x2160 into target/treasury and verifies that rendering leaves the simulated world unchanged. Chart and milestone history belongs to the current session. Existing saves retain up to 30 operating samples. No historical business-level fee payments or exact departmental payroll splits are reconstructed. Base pay uses current staff before village wages, funding and skill adjustments. F9 records the actual aggregate payroll.

## Follow-up before Stage C

- Have independent players compare the new guidance with their own cities, especially the first two weeks. Use an original player save if available.
- Review industry margins across more seeds and production chains. Sales, wages and tax rounding can yield occasional zero payments.
- Study the returns from advanced markets, venue demand and expensive optional services in larger towns. Validate the high-tax recovery path during an actual cash crisis.
- Keep the existing rules until those results justify a targeted proposal. No new price, yield, tax, subsidy or expense rules are authorized by this review.
