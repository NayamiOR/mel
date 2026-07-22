# mel

Melvor Idle 2 efficiency calculator. A CLI DSL tool for computing "what to craft for fastest XP" and "what to craft for most GP".

Cost = time. Output = XP (tagged by skill) or GP. No gold cost for materials (materials are self-gathered).

## Install

```sh
cargo build --release
# binary at target/release/mel
```

## Commands

| Command | Purpose |
|---------|---------|
| `mel get [qty] 'item' need <time>s` | Register raw material |
| `mel make [qty] 'item' give ... need ... with ...` | Register crafted item |
| `mel make 'item'` | Show cost breakdown for a single item |
| `mel xp <skill>` | Rank items by XP/sec for a skill |
| `mel gp` | Rank items by GP/sec |
| `mel import <file>` | Import (placeholder, not yet implemented) |

## DSL Syntax

### Register raw material

```
mel get [qty] 'item_name' need <total_seconds>s
```

- `qty` defaults to 1 (optional)
- `total_seconds` is the time to gather all `qty` items
- Per-unit cost = total_seconds / qty

```sh
mel get 'copper_ore' need 3s                  # 3s per ore
mel get 1000 'feather' need 2000s             # 2s per feather
```

### Register crafted item

```
mel make [qty] 'item_name' give <amount> <skill> xp [give <amount> gp] need <qty> 'material', ... with <steps> steps <secs>s
```

- `qty` defaults to 1 (product count per craft; cost is divided by this)
- `give` can appear multiple times (XP with skill tag, and/or GP)
- Skill names are case-insensitive (stored as lowercase internally)
- `with N steps Ms` = total craft time = N * M seconds
- Materials are comma-separated: `qty 'name'`

```sh
mel make 'copper_bar' give 15 smithing xp need 2 'copper_ore' with 1 steps 5s

mel make 'bronze_bar' give 20 smithing xp need 1 'copper_ore', 1 'tin_ore' with 3 steps 2s

mel make 'bronze_arrow' give 8 fletching xp give 20 gp need 1 'bronze_bar', 5 'feather' with 4 steps 2s

mel make 3 'iron_staff' give 39 smithing xp need 4 'iron_ore' with 4 steps 2s
```

### Query

```sh
mel xp smithing          # rank smithing items by XP/sec
mel gp                   # rank GP items by GP/sec
mel make 'bronze_arrow'  # show full cost breakdown
```

## Example Session

```
$ mel get 'copper_ore' need 3s
Registered raw material: copper_ore (1 in 3.0s, 3.0s each)

$ mel get 1000 'feather' need 2000s
Registered raw material: feather (1000 in 2000.0s, 2.0s each)

$ mel make 'copper_bar' give 15 smithing xp need 2 'copper_ore' with 1 steps 5s
Registered crafted item: copper_bar

$ mel make 3 'iron_staff' give 39 smithing xp need 4 'iron_ore' with 4 steps 2s
Registered crafted item: iron_staff

$ mel xp smithing
item             xp/sec    cost(s)         xp
iron_staff        4.179        9.3         39
copper_bar        1.364       11.0         15

$ mel make 'iron_staff'
iron_staff (crafted, produces 3 per craft)
  Materials:
    iron_ore             x4    cost:     20.0s (@ 5.0s each)
    ------------------------------
    Total materials:      20.0s
    Craft time:            8.0s (4 steps x 2.0s)
    Total cost:           28.0s
    Per unit:              9.3s (qty: 3)
  Outputs:
    XP (smithing)        39  (4.179/sec)
```

## Cost Calculation

Cost is computed by recursive DFS with memoization and cycle detection:

- **Raw material**: per-unit cost = gather_seconds / quantity
- **Crafted item**: per-unit cost = (sum of material costs + steps * step_seconds) / product_quantity
- **XP/sec** = xp_amount / per_unit_cost
- **GP/sec** = gp_amount / per_unit_cost

Circular dependencies (A depends on B, B depends on A) are detected and reported as errors. Missing dependencies are reported with a hint to register the item first.

## Data Storage

All data is stored in `mel_data.json` in the current working directory. The file is read on startup and written after every `get`/`make` operation. Re-registering an item with the same name overwrites the previous record.

## Project Layout

```
src/
  main.rs     clap subcommand dispatch + command handlers
  parser.rs   DSL tokenizer + keyword parser (hand-written)
  model.rs    Item enum (Raw/Crafted) + Output enum (Xp/Gp)
  cost.rs     Recursive cost calculation + cycle detection + ranking
  store.rs    JSON file persistence
  output.rs   Terminal table formatting
```
