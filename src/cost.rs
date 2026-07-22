use crate::model::{Item, Items, Output};
use std::collections::HashMap;

#[derive(Clone, PartialEq)]
pub(crate) enum Color {
    White,
    Gray,
    Black,
}

/// Returns the per-unit cost (in seconds) for an item.
/// Uses DFS with memoization and cycle detection.
pub fn unit_cost(
    items: &Items,
    memo: &mut HashMap<String, f64>,
    colors: &mut HashMap<String, Color>,
    name: &str,
) -> Result<f64, String> {
    if let Some(cached) = memo.get(name) {
        return Ok(*cached);
    }

    match colors.get(name).unwrap_or(&Color::White) {
        Color::Gray => return Err(format!("circular dependency: {name}")),
        Color::Black => {
            // Should have been in memo, but handle anyway
            if let Some(cached) = memo.get(name) {
                return Ok(*cached);
            }
            panic!("item {name} is Black but not in memo");
        }
        Color::White => {}
    }

    let item = items
        .get(name)
        .ok_or_else(|| format!("unknown item: {name}, register it first with: mel get '{name}' need <time>s"))?;

    colors.insert(name.to_string(), Color::Gray);

    let per_unit = match item {
        Item::Raw {
            quantity,
            gather_seconds,
        } => gather_seconds / *quantity as f64,

        Item::Crafted {
            quantity,
            materials,
            steps,
            step_seconds,
            ..
        } => {
            let material_cost: Result<f64, String> = materials
                .iter()
                .map(|(mat_name, mat_qty)| {
                    unit_cost(items, memo, colors, mat_name)
                        .map(|uc| uc * *mat_qty as f64)
                })
                .sum();
            let material_cost = material_cost?;
            let craft_time = *steps as f64 * step_seconds;
            let total = material_cost + craft_time;
            total / *quantity as f64
        }
    };

    colors.insert(name.to_string(), Color::Black);
    memo.insert(name.to_string(), per_unit);
    Ok(per_unit)
}

#[derive(Debug)]
pub struct XpEntry {
    pub item_name: String,
    pub xp_per_sec: f64,
    pub cost: f64,
    pub xp: f64,
}

#[derive(Debug)]
pub struct GpEntry {
    pub item_name: String,
    pub gp_per_sec: f64,
    pub cost: f64,
    pub gp: f64,
}

/// Rank all crafted items that provide XP for a given skill (case-insensitive).
/// Returns Err if any item has a broken dependency chain.
pub fn xp_ranking(items: &Items, skill: &str) -> Result<Vec<XpEntry>, String> {
    let skill_lower = skill.to_lowercase();
    let mut memo = HashMap::new();
    let mut colors = HashMap::new();
    let mut entries = Vec::new();

    for (name, item) in items {
        if let Item::Crafted { outputs, .. } = item {
            for out in outputs {
                if let Output::Xp {
                    amount,
                    skill: out_skill,
                } = out
                {
                    if out_skill.to_lowercase() == skill_lower {
                        let cost = unit_cost(items, &mut memo, &mut colors, name)?;
                        entries.push(XpEntry {
                            item_name: name.clone(),
                            xp_per_sec: amount / cost,
                            cost,
                            xp: *amount,
                        });
                    }
                }
            }
        }
    }

    entries.sort_by(|a, b| b.xp_per_sec.partial_cmp(&a.xp_per_sec).unwrap());
    Ok(entries)
}

/// Rank all crafted items that provide GP.
/// Returns Err if any item has a broken dependency chain.
pub fn gp_ranking(items: &Items) -> Result<Vec<GpEntry>, String> {
    let mut memo = HashMap::new();
    let mut colors = HashMap::new();
    let mut entries = Vec::new();

    for (name, item) in items {
        if let Item::Crafted { outputs, .. } = item {
            for out in outputs {
                if let Output::Gp { amount } = out {
                    let cost = unit_cost(items, &mut memo, &mut colors, name)?;
                    entries.push(GpEntry {
                        item_name: name.clone(),
                        gp_per_sec: amount / cost,
                        cost,
                        gp: *amount,
                    });
                }
            }
        }
    }

    entries.sort_by(|a, b| b.gp_per_sec.partial_cmp(&a.gp_per_sec).unwrap());
    Ok(entries)
}

pub struct ItemInfo {
    pub name: String,
    pub item: Item,
    pub unit_cost: f64,
    pub material_costs: Vec<(String, u64, f64)>, // (name, qty, unit_cost)
}

/// Gather detailed info about a single item.
pub fn item_info(items: &Items, name: &str) -> Result<ItemInfo, String> {
    let item = items.get(name).cloned().ok_or_else(|| {
        format!(
            "unknown item: {name}, register it first with: mel get '{name}' need <time>s"
        )
    })?;

    let mut memo = HashMap::new();
    let mut colors = HashMap::new();
    let uc = unit_cost(items, &mut memo, &mut colors, name)?;

    let material_costs = match &item {
        Item::Crafted { materials, .. } => materials
            .iter()
            .map(|(mat_name, mat_qty)| {
                let mut m2 = HashMap::new();
                let mut c2 = HashMap::new();
                let mat_uc =
                    unit_cost(items, &mut m2, &mut c2, mat_name).unwrap_or(f64::NAN);
                (mat_name.clone(), *mat_qty, mat_uc)
            })
            .collect(),
        Item::Raw { .. } => Vec::new(),
    };

    Ok(ItemInfo {
        name: name.to_string(),
        item,
        unit_cost: uc,
        material_costs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Item, Output};

    fn make_items() -> Items {
        let mut items = Items::new();
        items.insert(
            "copper_ore".into(),
            Item::Raw {
                quantity: 1,
                gather_seconds: 3.0,
            },
        );
        items.insert(
            "tin_ore".into(),
            Item::Raw {
                quantity: 1,
                gather_seconds: 4.0,
            },
        );
        items.insert(
            "copper_bar".into(),
            Item::Crafted {
                quantity: 1,
                materials: vec![("copper_ore".into(), 2)],
                steps: 1,
                step_seconds: 5.0,
                outputs: vec![Output::Xp {
                    amount: 15.0,
                    skill: "smithing".into(),
                }],
            },
        );
        items.insert(
            "bronze_arrow".into(),
            Item::Crafted {
                quantity: 1,
                materials: vec![("copper_bar".into(), 1), ("feather".into(), 5)],
                steps: 4,
                step_seconds: 2.0,
                outputs: vec![
                    Output::Xp {
                        amount: 8.0,
                        skill: "fletching".into(),
                    },
                    Output::Gp { amount: 20.0 },
                ],
            },
        );
        items.insert(
            "feather".into(),
            Item::Raw {
                quantity: 1,
                gather_seconds: 1.0,
            },
        );
        // iron_staff: qty=3 per craft
        items.insert(
            "iron_staff".into(),
            Item::Crafted {
                quantity: 3,
                materials: vec![("iron_ore".into(), 4)],
                steps: 4,
                step_seconds: 2.0,
                outputs: vec![Output::Xp {
                    amount: 39.0,
                    skill: "smithing".into(),
                }],
            },
        );
        items.insert(
            "iron_ore".into(),
            Item::Raw {
                quantity: 1000,
                gather_seconds: 5000.0,
            },
        );
        items
    }

    #[test]
    fn raw_material_cost() {
        let items = make_items();
        let mut memo = HashMap::new();
        let mut colors = HashMap::new();
        let cost = unit_cost(&items, &mut memo, &mut colors, "copper_ore").unwrap();
        assert!((cost - 3.0).abs() < 0.001);
    }

    #[test]
    fn raw_material_cost_with_qty() {
        let items = make_items();
        let mut memo = HashMap::new();
        let mut colors = HashMap::new();
        let cost = unit_cost(&items, &mut memo, &mut colors, "iron_ore").unwrap();
        // 5000s for 1000 ore = 5.0 per ore
        assert!((cost - 5.0).abs() < 0.001);
    }

    #[test]
    fn crafted_item_cost() {
        let items = make_items();
        let mut memo = HashMap::new();
        let mut colors = HashMap::new();
        // copper_bar: 2 copper_ore (3s each) + 1 step * 5s = 11s, per unit = 11s
        let cost = unit_cost(&items, &mut memo, &mut colors, "copper_bar").unwrap();
        assert!((cost - 11.0).abs() < 0.001);
    }

    #[test]
    fn nested_dependency_cost() {
        let items = make_items();
        let mut memo = HashMap::new();
        let mut colors = HashMap::new();
        // bronze_arrow: 1 copper_bar (11s) + 5 feather (1s each) + 4*2s = 11+5+8 = 24s
        let cost = unit_cost(&items, &mut memo, &mut colors, "bronze_arrow").unwrap();
        assert!((cost - 24.0).abs() < 0.001);
    }

    #[test]
    fn per_unit_cost_with_product_qty() {
        let items = make_items();
        let mut memo = HashMap::new();
        let mut colors = HashMap::new();
        // iron_staff: qty=3, 4 iron_ore (5s each) + 4*2s = 20+8=28, per unit = 28/3 ≈ 9.333
        let cost = unit_cost(&items, &mut memo, &mut colors, "iron_staff").unwrap();
        assert!((cost - 28.0 / 3.0).abs() < 0.01);
    }

    #[test]
    fn circular_dependency_detection() {
        let mut items = Items::new();
        items.insert(
            "a".into(),
            Item::Crafted {
                quantity: 1,
                materials: vec![("b".into(), 1)],
                steps: 1,
                step_seconds: 1.0,
                outputs: vec![],
            },
        );
        items.insert(
            "b".into(),
            Item::Crafted {
                quantity: 1,
                materials: vec![("a".into(), 1)],
                steps: 1,
                step_seconds: 1.0,
                outputs: vec![],
            },
        );

        let mut memo = HashMap::new();
        let mut colors = HashMap::new();
        let result = unit_cost(&items, &mut memo, &mut colors, "a");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("circular dependency"));
    }

    #[test]
    fn unknown_item_error() {
        let items = Items::new();
        let mut memo = HashMap::new();
        let mut colors = HashMap::new();
        let result = unit_cost(&items, &mut memo, &mut colors, "nonexistent");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown item"));
    }

    #[test]
    fn xp_per_sec_calculation() {
        let items = make_items();
        let rankings = xp_ranking(&items, "smithing").unwrap();
        assert_eq!(rankings.len(), 2);

        // copper_bar: 15xp / 11s ≈ 1.3636
        let copper_bar = rankings.iter().find(|e| e.item_name == "copper_bar").unwrap();
        assert!((copper_bar.xp_per_sec - 15.0 / 11.0).abs() < 0.01);

        // iron_staff: 39xp / (28/3)s = 39*3/28 ≈ 4.1786
        let iron_staff = rankings.iter().find(|e| e.item_name == "iron_staff").unwrap();
        assert!((iron_staff.xp_per_sec - 39.0 * 3.0 / 28.0).abs() < 0.01);

        // iron_staff should rank higher (sorted by xp/sec desc)
        assert_eq!(rankings[0].item_name, "iron_staff");
        assert_eq!(rankings[1].item_name, "copper_bar");
    }

    #[test]
    fn gp_per_sec_calculation() {
        let items = make_items();
        let rankings = gp_ranking(&items).unwrap();
        assert_eq!(rankings.len(), 1);

        let arrow = &rankings[0];
        assert_eq!(arrow.item_name, "bronze_arrow");
        // 20gp / 24s ≈ 0.8333
        assert!((arrow.gp_per_sec - 20.0 / 24.0).abs() < 0.01);
    }

    #[test]
    fn xp_ranking_reports_broken_dependency() {
        let mut items = Items::new();
        items.insert(
            "broken".into(),
            Item::Crafted {
                quantity: 1,
                materials: vec![("nonexistent".into(), 1)],
                steps: 1,
                step_seconds: 1.0,
                outputs: vec![Output::Xp {
                    amount: 10.0,
                    skill: "test".into(),
                }],
            },
        );
        let result = xp_ranking(&items, "test");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown item"));
    }

    #[test]
    fn gp_ranking_reports_circular_dependency() {
        let mut items = Items::new();
        items.insert(
            "a".into(),
            Item::Crafted {
                quantity: 1,
                materials: vec![("b".into(), 1)],
                steps: 1,
                step_seconds: 1.0,
                outputs: vec![Output::Gp { amount: 10.0 }],
            },
        );
        items.insert(
            "b".into(),
            Item::Crafted {
                quantity: 1,
                materials: vec![("a".into(), 1)],
                steps: 1,
                step_seconds: 1.0,
                outputs: vec![Output::Gp { amount: 5.0 }],
            },
        );
        let result = gp_ranking(&items);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("circular dependency"));
    }

    #[test]
    fn memoization_avoids_recomputation() {
        let items = make_items();
        let mut memo = HashMap::new();
        let mut colors = HashMap::new();

        // First call populates memo
        let _ = unit_cost(&items, &mut memo, &mut colors, "bronze_arrow").unwrap();

        // copper_ore should be memoized
        assert!(memo.contains_key("copper_ore"));
        assert!(memo.contains_key("copper_bar"));
        assert!(memo.contains_key("bronze_arrow"));
    }
}
