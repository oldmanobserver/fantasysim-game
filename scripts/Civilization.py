"""Build a local six-town report from a completed civilization_decades log."""
import argparse
import csv
import json
from pathlib import Path

TOWNS = 6
DAYS = 360
TICKS = DAYS * 720
STATEMENTS = ("revenue", "spending", "wages", "dividends")
PRESSURE = ("food_days", "low_job_days", "hardship_days", "arrears_days")
SCORES = ("food_pct", "employed_pct", "firms_pct", "affordable_pct")


def read_log(path, partial):
    raw = path.read_bytes()
    text = raw.decode("utf-16" if raw.startswith((b"\xff\xfe", b"\xfe\xff")) else "utf-8-sig")
    rows = [json.loads(line[4:]) for line in text.splitlines() if line.startswith("CIV ")]
    if not partial and "test result: ok. 1 passed;" not in text:
        raise ValueError("Expected one completed endurance test. Use --partial for an interim report.")
    if len(rows) < 2:
        raise ValueError("No completed years")
    for year, row in enumerate(rows):
        state = row["state"]
        if row["year"] != year or state["tick"] != year * TICKS:
            raise ValueError(f"Nonconsecutive sample at year {year}")
        if [town["id"] for town in state["towns"]] != list(range(1, TOWNS + 1)):
            raise ValueError(f"Unexpected towns at year {year}")
        if year:
            if len(row["distress"]) != TOWNS or any(
                len(days) != 4 or not all(0 <= d <= DAYS for d in days)
                for days in row["distress"]
            ):
                raise ValueError(f"Invalid daily counts at year {year}")
            previous = len(rows[year - 1]["state"]["alliances"])
            if previous + row["formed"] - row["ended"] != len(state["alliances"]):
                raise ValueError(f"Alliance counts disagree at year {year}")
    return rows


def summarize(rows):
    annual, towns, passes = [], [], []
    previous = {}
    for row in rows:
        year = row["year"]
        state = row["state"]
        cities = state["towns"]
        links = state["passes"]
        pressure = row.get("distress", [[None] * 4 for _ in cities])
        finances = {}
        statements = STATEMENTS + (("comforts",) if "investments" in cities[0] else ())
        if "expansions" in cities[0]:
            statements += ("domestic",)
        if "crisis_losses" in cities[0]:
            statements += ("overhead", "at_risk_days")
        accounts = row.get("accounts", [[0] * len(statements) for _ in cities])
        if "home_cash" in cities[0]:
            if (year and "accounts" not in row) or len(accounts) != TOWNS or any(
                len(amounts) != len(statements) for amounts in accounts
            ):
                raise ValueError(f"Incomplete statements at year {year}")
            if "domestic" in statements and any(not 0 <= a[statements.index("domestic")] <= a[statements.index("comforts")] for a in accounts):
                raise ValueError(f"Invalid local orders at year {year}")
            finances = dict(zip(statements, map(sum, zip(*accounts))))
            for key in ("home_cash", "firm_cash"):
                finances[key] = sum(t[key] for t in cities)
        for city, days, amounts in zip(cities, pressure, accounts):
            fields = dict(city)
            if finances:
                fields.update(zip(statements, amounts))
            fields.update(zip(SCORES, fields.pop("prosperity")))
            towns.append(dict(year=year, **fields, **dict(zip(PRESSURE, days))))
        for route in links:
            fields = dict(route)
            a, b = fields.pop("ids")
            passes.append(dict(year=year, a=a, b=b, **fields))

        # Each successful delivery is recorded at both endpoints.
        loads, unmatched = divmod(sum(t["shipments"] for t in cities), 2)
        if unmatched:
            raise ValueError("Missing endpoint for a completed load")
        totals = dict(loads=loads, migrants=sum(t["arrived"] for t in cities))
        for key in ("battles", "signed", "renewed", "expired", "declined", "raids",
                    "stolen", "wins", "defeats"):
            totals[key] = sum(p[key] for p in links)
        if "investments" in cities[0]:
            for key in ("births", "deaths", "recruits", "investments", "returns"):
                totals[key] = sum(t[key] for t in cities)
        if "expansions" in cities[0]:
            totals["expansions"] = sum(t["expansions"] for t in cities)
        if "crisis_losses" in cities[0]:
            for key in ("crisis_losses", "crew_cost", "floods"):
                totals[key] = sum(t[key] for t in cities)
            finances["emergency_due"] = sum(t["emergency_due"] for t in cities)
            finances["gini"] = round(sum(t["gini"] for t in cities) / TOWNS, 1)
        if "repair_cost" in cities[0]:
            for key in ("repair_cost", "cleared"):
                totals[key] = sum(t[key] for t in cities)
            finances["damaged"] = sum(t["damaged"] for t in cities)
        if "sheltered" in cities[0]:
            for key in ("sheltered", "exposed_days", "lodging", "local_returns", "refugees",
                        "job_days", "tracked_days", "rations", "levee_cost"):
                totals[key] = sum(t[key] for t in cities)
            if any(t["job_days"] > t["tracked_days"] or t["refugees"] > t["arrived"]
                   for t in cities):
                raise ValueError(f"Invalid disaster resettlement totals at year {year}")
        if "reviews" in cities[0]:
            for key in ("reviews", "stable", "interrupted", "arrival_reviews", "integrated",
                        "later_days", "later_jobs", "prolonged", "tension"):
                totals[key] = sum(t[key] for t in cities)
            if any(t["later_jobs"] > t["later_days"] or t["stable"] > t["reviews"]
                   or t["integrated"] > min(t["arrival_reviews"], t["stable"]) for t in cities):
                raise ValueError(f"Invalid integration totals at year {year}")
        if "hosted" in cities[0]:
            for key in ("hosted", "wings", "donations", "faith"):
                totals[key] = sum(t[key] for t in cities)
            if any(t["hosted"] > t["sheltered"] for t in cities):
                raise ValueError(f"Invalid hosted nights at year {year}")
            quotes = [t["rent_quote"] for t in cities if t["rent_quote"] is not None]
            finances["rent_towns"] = len(quotes)
            finances["rent_mean"] = round(sum(quotes) / len(quotes), 2) if quotes else 0
            finances["rent_gap"] = sum(t["rent_gap"] for t in cities)
        if "spells" in cities[0]:
            for key in ("poor_home_days", "spells", "recoveries", "rises", "falls"):
                totals[key] = sum(t[key] for t in cities)
            if any(t["recoveries"] > t["spells"] or t["spells"] * 7 > t["poor_home_days"]
                   for t in cities):
                raise ValueError(f"Inconsistent poverty history at year {year}")
        if "leases" in cities[0]:
            for key in ("leases", "renewals", "stipends"):
                totals[key] = sum(t[key] for t in cities)
            exposure = row.get("exposure", [] if year else [[0, 0]] * 4)
            if len(exposure) != 4 or any(not 0 <= missed <= days for days, missed in exposure):
                raise ValueError(f"Invalid household exposure at year {year}")
            for label, (days, missed) in zip(("human", "dwarf", "elf", "mixed"), exposure):
                finances[label + "_days"] = days
                finances[label + "_exposed"] = missed
        if "aid_received" in cities[0]:
            totals["aid"] = sum(t["aid_received"] for t in cities)
            if totals["aid"] != sum(t["aid_sent"] for t in cities):
                raise ValueError(f"Unbalanced grants at year {year}")
            totals["patrols"] = sum(p["patrols"] for p in links)
        delta = {key: value - previous.get(key, 0) for key, value in totals.items()}
        if min(delta.values()) < 0:
            raise ValueError(f"Counter went backwards at year {year}")
        previous = totals
        annual.append(dict(
            year=year, people=sum(t["people"] for t in cities),
            cash=sum(t["cash"] for t in cities), debt=sum(t["debt"] for t in cities),
            alliances=len(state["alliances"]), formed=row.get("formed", 0),
            ended=row.get("ended", 0), **delta,
            **{key: sum(counts) if year else None
               for key, counts in zip(PRESSURE, zip(*pressure))},
            **finances,
            sim_s=row.get("sim_us", 0) / 1e6,
            median_ms=row.get("median_day_us", 0) / 1000,
            p95_ms=row.get("p95_day_us", 0) / 1000,
            bytes=row.get("bytes", 0), reload_ms=row.get("roundtrip_us", 0) / 1000
        ))
    return annual, towns, passes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("--partial", action="store_true")
    args = parser.parse_args()
    rows = read_log(args.log, args.partial)
    annual, towns, passes = summarize(rows)
    out = args.log.parent / (args.log.stem + "-report")
    out.mkdir(exist_ok=True)
    for name, table in [("region", annual), ("towns", towns), ("passes", passes)]:
        with (out / (name + ".csv")).open("w", encoding="utf-8", newline="") as stream:
            if table:
                writer = csv.DictWriter(stream, fieldnames=list(table[0]))
                writer.writeheader()
                writer.writerows(table)
    template = Path(__file__).with_suffix(".html").read_text(encoding="utf-8")
    data = json.dumps(dict(annual=annual, towns=towns,
                           edges=[r["state"]["alliances"] for r in rows],
                           stress=rows[0].get("stress", False), partial=args.partial, aid=rows[0].get("aid", False), zoning=rows[0].get("weekly_zoning", True)), allow_nan=False).replace("<", r"\u003c")
    (out / "index.html").write_text(template.replace("/*REPORT*/", data), encoding="utf-8")
    print(f"{len(rows) - 1} complete years in {out}")


if __name__ == "__main__":
    main()
