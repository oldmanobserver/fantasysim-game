//! Keep only the pure, unrotated part of a lot. A change to the street,
//! terrace, trees or room cut still applies to the copied vertices this frame.
use super::*;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Input {
    pub p: V,
    pub kind: Use,
    pub dims: (f32, f32),
    pub repaired: bool,
    pub state: Facade,
}
type Vertices = Box<[[f32; 6]]>;
#[derive(Default)]
struct Parcels {
    entries: HashMap<Id, (Input, Vertices)>,
    order: VecDeque<Id>,
    bytes: usize,
}
thread_local! {
    static CACHE: RefCell<Parcels> = RefCell::default();
}

pub(super) fn draw(mesh: &mut Mesh, id: Id, input: Input) {
    CACHE.with_borrow_mut(|cache| {
        cache.append(mesh, id, input);
    });
}

impl Parcels {
    fn append(&mut self, mesh: &mut Mesh, id: Id, input: Input) -> bool {
        if let Some((old, points)) = self.entries.get(&id) {
            if *old == input {
                mesh.0.extend_from_slice(points);
                return true;
            }
        }
        let start = mesh.0.len();
        grounds::draw(
            mesh,
            input.p,
            input.kind,
            id,
            input.dims,
            input.repaired,
            input.state,
        );
        let points = &mesh.0[start..];
        let bytes = std::mem::size_of_val(points);
        const BUDGET: usize = 32 * 1024 * 1024;
        if bytes > BUDGET || bytes == 0 {
            return false;
        }
        if let Some((_, old)) = self.entries.insert(id, (input, points.into())) {
            self.bytes -= std::mem::size_of_val(&*old);
        } else {
            self.order.push_back(id);
        }
        self.bytes += bytes;
        while self.bytes > BUDGET {
            let oldest = self.order.pop_front().unwrap();
            let (_, entry) = self.entries.remove(&oldest).unwrap();
            self.bytes -= std::mem::size_of_val(&*entry);
        }
        false
    }
}
#[test]
fn redevelopment_rebuilds_only_the_changed_shell() {
    let mut cache = Parcels::default();
    let mut m = Mesh::default();
    let mut a = Input {
        p: point(21),
        kind: Homes,
        dims: (2., 2.),
        repaired: false,
        state: Facade::default(),
    };
    let b = Input { p: point(22), ..a };
    assert!(!cache.append(&mut m, 21, a));
    assert!(!cache.append(&mut m, 22, b));
    let first = m.0.clone();
    for v in &mut m.0 {
        v[1] += 12.;
    }
    m.0.clear();
    assert!(cache.append(&mut m, 21, a));
    assert!(cache.append(&mut m, 22, b));
    assert_eq!(first, m.0);
    a.state.wear = 2;
    assert!(!cache.append(&mut m, 21, a));
    assert!(cache.append(&mut m, 22, b));
    a.repaired = true;
    assert!(!cache.append(&mut m, 21, a));
    a.dims = (3., 3.);
    assert!(!cache.append(&mut m, 21, a));
    assert_eq!(cache.order.len(), 2);
}
