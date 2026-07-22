mod cost;
mod model;
mod output;
mod parser;
mod store;

use clap::{Parser, Subcommand};
use model::Item;
use parser::extract_qty_item;
use std::process;

#[derive(Parser)]
#[command(name = "mel", about = "Melvor Idle 2 Efficiency Calculator")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Register a raw material: mel get [qty] 'item' need <seconds>s
    Get {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 1..)]
        args: Vec<String>,
    },
    /// Register a crafted item or query one: mel make [qty] 'item' [give ... need ... with ...]
    Make {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 1..)]
        args: Vec<String>,
    },
    /// List items giving XP for a skill, sorted by XP/sec
    Xp {
        skill: String,
    },
    /// List items with GP output, sorted by GP/sec
    Gp,
    /// Import data (not yet implemented)
    Import {
        file: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();
    let mut store = store::load();

    let result = match cli.command {
        Command::Get { args } => cmd_get(&mut store, &args),
        Command::Make { args } => cmd_make(&mut store, &args),
        Command::Xp { skill } => cmd_xp(&store, &skill),
        Command::Gp => cmd_gp(&store),
        Command::Import { file: _ } => {
            println!("import: not yet implemented");
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        process::exit(1);
    }
}

fn cmd_get(store: &mut model::Items, args: &[String]) -> Result<(), String> {
    let (qty, item_name, rest) = extract_qty_item(args)?;
    let parsed = parser::parse_get(&rest)?;

    let per_unit = parsed.seconds / qty as f64;
    store.insert(
        item_name.clone(),
        Item::Raw {
            quantity: qty,
            gather_seconds: parsed.seconds,
        },
    );
    store::save(store)?;
    println!(
        "Registered raw material: {} ({} in {:.1}s, {:.1}s each)",
        item_name, qty, parsed.seconds, per_unit
    );
    Ok(())
}

fn cmd_make(store: &mut model::Items, args: &[String]) -> Result<(), String> {
    let (qty, item_name, rest) = extract_qty_item(args)?;

    if rest.is_empty() {
        // Query mode: show item info
        let info = cost::item_info(store, &item_name)?;
        output::print_item_info(&info);
        return Ok(());
    }

    // Registration mode
    let parsed = parser::parse_make(&rest)?;
    store.insert(
        item_name.clone(),
        Item::Crafted {
            quantity: qty,
            materials: parsed.materials,
            steps: parsed.steps,
            step_seconds: parsed.step_seconds,
            outputs: parsed.outputs,
        },
    );
    store::save(store)?;
    println!("Registered crafted item: {}", item_name);
    Ok(())
}

fn cmd_xp(store: &model::Items, skill: &str) -> Result<(), String> {
    let entries = cost::xp_ranking(store, skill)?;
    output::print_xp_table(&entries, skill);
    Ok(())
}

fn cmd_gp(store: &model::Items) -> Result<(), String> {
    let entries = cost::gp_ranking(store)?;
    output::print_gp_table(&entries);
    Ok(())
}
