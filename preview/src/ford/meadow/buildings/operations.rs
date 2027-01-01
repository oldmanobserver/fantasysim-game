//! Directory filters operate on the same data as the selected property card.
use super::*;
use std::collections::BTreeMap;
pub(super) type Index = BTreeMap<Id, Metrics>;
const FIELDS: [&str; 5] = ["Search all", "Products", "Inventory", "Owners", "Employees"];
const SORTS: [&str; 7] = [
    "Name",
    "Visitors",
    "Staff",
    "Capacity",
    "Utilization",
    "Address",
    "Status",
];
const STATUS: [&str; 12] = [
    "All statuses",
    "Problems",
    "Under construction",
    "Unstaffed",
    "Understaffed",
    "No road access",
    "Closed",
    "Vacant",
    "Occupied",
    "Staffed",
    "Free guest beds",
    "Blocked delivery",
];
#[derive(Default)]
pub(super) struct Options {
    pub(super) district: Option<Id>,
    pub(super) status: usize,
    pub(super) sort: usize,
    pub(super) field: usize,
    pub(super) detail: Option<(Id, usize)>,
}
fn district(city: &City, id: Id) -> Id {
    city.service_road(id)
        .or_else(|| city.estate_road(id))
        .map(|i| city.network[i as usize])
        .or_else(|| city.district(id))
        .unwrap_or(SIZE)
}
fn district_name(id: Id) -> String {
    if id == SIZE {
        "Disconnected".into()
    } else {
        format!("District #{id}")
    }
}
impl Options {
    pub(super) fn cycle(&mut self, a: Action, city: &City) {
        match a {
            Network => {
                let mut ids: Vec<_> = entries(city).iter().map(|e| district(city, e.id)).collect();
                ids.sort_unstable();
                ids.dedup();
                self.district = ids
                    .into_iter()
                    .find(|&id| self.district.is_none_or(|old| id > old));
            }
            Status => self.status = (self.status + 1) % STATUS.len(),
            Sort => self.sort = (self.sort + 1) % SORTS.len(),
            Field => self.field = (self.field + 1) % FIELDS.len(),
            _ => unreachable!(),
        }
    }
    pub(super) fn controls(&self, c: &mut Canvas<Button>) {
        let b = Button::Buildings;
        c.button(
            [481., 155., 185., 31.],
            &self
                .district
                .map_or_else(|| "All districts".into(), district_name),
            b(Network),
            self.district.is_some(),
        );
        c.button(
            [672., 155., 190., 31.],
            STATUS[self.status],
            b(Status),
            self.status != 0,
        );
        c.button(
            [868., 155., 200., 31.],
            &format!("Sort by {}", SORTS[self.sort]),
            b(Sort),
            self.sort != 0,
        );
        c.button(
            [1074., 155., 179., 31.],
            FIELDS[self.field],
            b(Field),
            self.field != 0,
        );
    }
    pub(super) fn accepts(&self, city: &City, r: &Entry, m: &Metrics, q: &str) -> bool {
        let net = district(city, r.id);
        if self.district.is_some_and(|i| i != net)
            || !match self.status {
                0 => true,
                1 => m.problems,
                10 => free_beds(city, r) > 0,
                i => m.status.starts_with(STATUS[i]),
            }
        {
            return false;
        }
        let contains = |s: &str| !s.is_empty() && s.to_lowercase().contains(q);
        let employee = || {
            m.employees
                .iter()
                .any(|&who| contains(&city.resident_name(who)))
        };
        match self.field {
            1 => contains(&m.production),
            2 => contains(&m.inventory),
            3 => contains(&m.owner_label),
            4 => employee(),
            _ => {
                q.is_empty()
                    || contains(&r.name)
                    || contains(&r.kind)
                    || contains(&r.address)
                    || contains(CATEGORIES[r.category])
                    || contains(&format!("#{}", r.id))
                    || contains(&district_name(net))
                    || contains(&m.owner_label)
                    || contains(&m.status)
                    || contains(&m.production)
                    || contains(&m.inventory)
                    || employee()
            }
        }
    }
    pub(super) fn order(&self, rows: &mut [Entry], idx: &Index) {
        rows.sort_by(|a, b| {
            let (x, y) = (&idx[&a.id], &idx[&b.id]);
            match self.sort {
                1 => y.visitors.cmp(&x.visitors),
                2 => y.staff.cmp(&x.staff),
                3 => y.capacity.cmp(&x.capacity),
                4 => y.utilization.cmp(&x.utilization),
                5 => a.address.cmp(&b.address),
                6 => x.status.cmp(&y.status),
                _ => std::cmp::Ordering::Equal,
            }
            .then_with(|| (&a.name, &a.address, a.id).cmp(&(&b.name, &b.address, b.id)))
        });
    }
    pub(super) fn column(&self, m: &Metrics) -> String {
        match self.sort {
            1 => format!("Visitors   {}", number(m.visitors)),
            2 => format!("Staff   {}", number(m.staff)),
            3 => format!("Capacity   {}", number(m.capacity)),
            4 => format!("Use   {}", percent(m.utilization)),
            _ => m.status.clone(),
        }
    }
}
fn number(n: Option<u32>) -> String {
    n.map_or_else(|| "-".into(), |i| i.to_string())
}
fn percent(n: Option<u32>) -> String {
    n.map_or_else(|| "-".into(), |i| format!("{i}%"))
}
fn value(s: &str) -> &str {
    if s.is_empty() {
        "-"
    } else {
        s
    }
}
fn free_beds(city: &City, r: &Entry) -> u32 {
    if r.category != 2 || !city.world.lots[&r.id].built() {
        return 0;
    }
    city.free_guest_beds(r.id)
}
pub(super) fn card(c: &mut Canvas<Button>, city: &City, r: &Entry, m: &Metrics, page: usize) {
    ribbon::frame(c, [344., 199., 908., 309.]);
    let b = Button::Buildings;
    c.fitted(
        360.,
        212.,
        640.,
        1,
        &format!(
            "{}   /   {}   /   {}",
            r.name,
            district_name(district(city, r.id)),
            m.status
        ),
        GOLD,
    );
    c.button([1072., 207., 165., 30.], "Back to results", b(Back), false);
    let unit = match r.category {
        1 => "Beds",
        2 => "Guest places",
        3 | 4 | 6 => "Work posts",
        _ => "Capacity",
    };
    let lines = [
        format!(
            "Visitors   {}      Staff   {}      {unit}   {}      Use   {}",
            number(m.visitors),
            number(m.staff),
            number(m.capacity),
            percent(m.utilization)
        ),
        if r.category == 2 && city.guest_beds(r.id) > 0 {
            format!(
                "Owner     {}     /     Free guest beds   {}",
                value(&m.owner_label),
                free_beds(city, r)
            )
        } else {
            format!("Owner     {}", value(&m.owner_label))
        },
        format!("Products     {}", value(&m.production)),
        format!("Available stock     {}", value(&m.inventory)),
    ];
    for (j, line) in lines.iter().enumerate() {
        c.fitted(360., 248. + j as f32 * 27., 873., 0, line, WHITE);
    }
    let mut links = vec![];
    for (label, who) in m
        .owners
        .iter()
        .map(|i| ("Owner", *i))
        .chain(m.employees.iter().map(|i| ("Employee", *i)))
    {
        links.push((
            format!("{label}   /   {}", city.resident_name(who)),
            Button::Journal(who),
        ));
    }
    for &id in &m.suppliers {
        links.push((
            format!("Supplier   /   {}", city.street_address(id)),
            Button::Locate(id),
        ));
    }
    let last = links.len().saturating_sub(1) / 6;
    let page = page.min(last);
    c.fitted(
        360.,
        362.,
        550.,
        0,
        &format!(
            "Employees   {}     Suppliers   {}     Page {} of {}",
            m.employees.len(),
            m.suppliers.len(),
            page + 1,
            last + 1
        ),
        SOFT,
    );
    if page > 0 {
        c.button(
            [975., 354., 125., 28.],
            "Previous",
            b(Details(r.id, page - 1)),
            false,
        );
    }
    if page < last {
        c.button(
            [1106., 354., 130., 28.],
            "More",
            b(Details(r.id, page + 1)),
            false,
        );
    }
    for (i, (label, action)) in links.into_iter().skip(page * 6).take(6).enumerate() {
        c.button(
            [
                360. + (i % 2) as f32 * 443.,
                388. + (i / 2) as f32 * 38.,
                434.,
                33.,
            ],
            &label,
            action,
            false,
        );
    }
}
