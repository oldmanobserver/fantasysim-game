//! Transient roster shared across ticks and cloned towns. Validate each input
//! before reuse so editor operations, undo, growth and restores need no flags.
use super::*;
#[derive(Default)]
pub(super) struct Index {
    inputs: Vec<(Id, Id, Option<Use>)>,
    pub(super) sites: BTreeMap<Id, Use>,
    pub(super) fronts: Vec<Id>,
    pub(super) dwellings: usize,
}
impl City {
    pub(super) fn property_index(&mut self, dense: bool) -> Arc<Index> {
        let inputs = || {
            self.world.plots.iter().map(|(&id, p)| {
                let lot = self.world.lots[&id];
                (id, p.front, lot.built().then_some(lot.kind))
            })
        };
        if let Some(current) = &self.properties {
            if current.fronts.is_empty() != dense
                && current.inputs.len() == self.world.plots.len()
                && inputs().eq(current.inputs.iter().copied())
            {
                return Arc::clone(current);
            }
        }
        let mut index = Index {
            inputs: inputs().collect(),
            ..Default::default()
        };
        if dense {
            index.fronts.resize(SIZE as usize, SIZE);
        }
        for &(id, front, kind) in &index.inputs {
            if dense {
                index.fronts[id as usize] = front;
            }
            if let Some(kind) = kind {
                index.dwellings += usize::from(kind == Homes);
                index.sites.insert(id, kind);
            }
        }
        let next = Arc::new(index);
        self.properties = Some(Arc::clone(&next));
        next
    }
}
#[test]
fn property_index_changes_only_with_inputs() -> Result<(), String> {
    let mut c = metro(1)?;
    for _ in 0..24 {
        c.step();
    }
    let a = c.property_index(true);
    assert!(Arc::ptr_eq(&a, &c.property_index(true)));
    let (&id, _) = a.sites.iter().next().unwrap();
    let mut clone = c.clone();
    clone.world.lots.get_mut(&id).unwrap().progress = 0;
    assert!(!clone.property_index(true).sites.contains_key(&id));
    assert!(Arc::ptr_eq(&a, &c.property_index(true)));
    let lot = c.world.plots.get_mut(&id).unwrap();
    lot.front += 1;
    assert_ne!(a.fronts, c.property_index(true).fronts);
    assert!(c.property_index(false).fronts.is_empty());
    Ok(())
}
