use crate::cost::{GpEntry, ItemInfo, XpEntry};
use crate::model::{Item, Output};

pub fn print_xp_table(entries: &[XpEntry], skill: &str) {
    if entries.is_empty() {
        println!("No items found giving XP for skill: {skill}");
        return;
    }

    let max_name = entries
        .iter()
        .map(|e| e.item_name.len())
        .max()
        .unwrap_or(4)
        .max(4);
    let name_w = max_name + 2;

    println!(
        "{:<name_w$} {:>10} {:>10} {:>10}",
        "item", "xp/sec", "cost(s)", "xp"
    );
    for e in entries {
        println!(
            "{:<name_w$} {:>10.3} {:>10.1} {:>10.0}",
            e.item_name, e.xp_per_sec, e.cost, e.xp
        );
    }
}

pub fn print_gp_table(entries: &[GpEntry]) {
    if entries.is_empty() {
        println!("No items found with GP output.");
        return;
    }

    let max_name = entries
        .iter()
        .map(|e| e.item_name.len())
        .max()
        .unwrap_or(4)
        .max(4);
    let name_w = max_name + 2;

    println!(
        "{:<name_w$} {:>10} {:>10} {:>10}",
        "item", "gp/sec", "cost(s)", "gp"
    );
    for e in entries {
        println!(
            "{:<name_w$} {:>10.3} {:>10.1} {:>10.0}",
            e.item_name, e.gp_per_sec, e.cost, e.gp
        );
    }
}

pub fn print_item_info(info: &ItemInfo) {
    match &info.item {
        Item::Raw {
            quantity,
            gather_seconds,
        } => {
            let per_unit = gather_seconds / *quantity as f64;
            println!("{} (raw material)", info.name);
            println!("  Gather: {} in {:.1}s total", quantity, gather_seconds);
            println!("  Per unit cost: {:.1}s", per_unit);
        }
        Item::Crafted {
            quantity,
            materials: _,
            steps,
            step_seconds,
            outputs,
        } => {
            println!("{} (crafted, produces {} per craft)", info.name, quantity);
            println!("  Materials:");
            let mut total_mat = 0.0;
            for (mat_name, mat_qty, mat_uc) in &info.material_costs {
                let line_cost = mat_uc * *mat_qty as f64;
                total_mat += line_cost;
                println!(
                    "    {:<20} x{:<4} cost: {:>8.1}s (@ {:.1}s each)",
                    mat_name, mat_qty, line_cost, mat_uc
                );
            }
            let craft_time = *steps as f64 * step_seconds;
            let total = total_mat + craft_time;
            println!("    {}", "-".repeat(30));
            println!("    Total materials:  {:>8.1}s", total_mat);
            println!("    Craft time:       {:>8.1}s ({} steps x {:.1}s)", craft_time, steps, step_seconds);
            println!("    Total cost:       {:>8.1}s", total);
            println!("    Per unit:         {:>8.1}s (qty: {})", info.unit_cost, quantity);

            println!("  Outputs:");
            for out in outputs {
                match out {
                    Output::Xp { amount, skill } => {
                        let rate = amount / info.unit_cost;
                        println!(
                            "    XP ({}){:>10.0}  ({:.3}/sec)",
                            skill,
                            amount,
                            rate
                        );
                    }
                    Output::Gp { amount } => {
                        let rate = amount / info.unit_cost;
                        println!("    GP        {:>10.0}  ({:.3}/sec)", amount, rate);
                    }
                }
            }
        }
    }
}
