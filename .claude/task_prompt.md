# Task: Implement `mel` — Melvor Idle 2 Efficiency Calculator CLI

You are implementing a Rust CLI tool called `mel`. The project skeleton already exists (Cargo.toml with edition 2024, empty src/main.rs).

## What to build

A one-liner CLI DSL tool with persistent JSON storage. Users register game items (raw materials and crafted recipes) via commands, then query efficiency rankings.

## DSL Syntax

### Register raw material (gathering)
```
mel get [qty] 'item_name' need <seconds>s
```
- `qty` defaults to 1, can be omitted
- `<seconds>s` is total time to gather all `qty` items
- per-unit cost = seconds / qty

Examples:
```
mel get 'copper_ore' need 3s
mel get 1000 'iron_ore' need 5000s
```

### Register crafted item (manufacturing)
```
mel make [qty] 'item_name' give <amount> <skill> xp [give <amount> gp] need <qty1> 'material1', <qty2> 'material2' with <steps> steps <secs>s
```
- `qty` defaults to 1 (product count per craft; cost is divided by this)
- `give` can appear multiple times (XP with skill tag, and/or GP)
- skill names are case-insensitive (store as lowercase)
- `with N steps Ms` = total craft time = N * M seconds
- materials are comma-separated: `qty 'name'`

Examples:
```
mel make 'copper_bar' give 15 smithing xp need 2 'copper_ore' with 1 steps 5s

mel make 'bronze_arrow' give 8 fletching xp give 20 gp need 1 'bronze_bar', 5 'feather' with 4 steps 2s

mel make 3 'iron_staff' give 39 smithing xp need 4 'iron_ore' with 4 steps 2s
```

### Query commands
```
mel xp <skill>          # list all crafted items giving XP for this skill, sorted by XP/sec descending
mel gp                  # list all items with GP output, sorted by GP/sec descending
mel make 'item_name'    # show cost breakdown and all outputs for a single item
```

### Overwrite semantics
Re-registering the same item name replaces the entire record. No delete command needed.

## Data Model

Two types of items:
1. **Raw material** (registered via `mel get`): has only a gather time. These are leaf nodes in the cost DAG.
2. **Crafted item** (registered via `mel make`): has materials list, craft steps/time, and outputs (XP/GP). These are internal nodes.

## Cost Calculation (recursive DFS + memo + cycle detection)

```
unit_cost(item):
  if item in memo: return memo[item]

  if item is raw material:
    cost = total_gather_seconds / quantity
    memo[item] = cost
    return cost

  if item is crafted:
    # cycle detection via coloring (White/Gray/Black)
    if item is Gray (currently being computed): ERROR "circular dependency: <item>"
    mark item Gray
    
    material_cost = sum(unit_cost(mat) * qty for each material)
    total_cost = material_cost + steps * step_seconds
    unit = total_cost / product_quantity
    
    mark item Black
    memo[item] = unit
    return unit

  if item not found: ERROR "unknown item: <item>"
```

**XP/sec** = xp_amount / unit_cost
**GP/sec** = gp_amount / unit_cost

## Storage

- Single JSON file at `mel_data.json` in the current working directory
- On startup: if file exists, deserialize into an in-memory map; if not, start empty
- After every write operation (make/get): re-serialize and write back atomically
- Structure: a flat map of item_name -> item record

Use serde for serialization. Design the structs so both raw materials and crafted items serialize cleanly.

Suggested JSON structure:
```json
{
  "copper_ore": {
    "type": "raw",
    "quantity": 1,
    "gather_seconds": 3
  },
  "copper_bar": {
    "type": "crafted",
    "quantity": 1,
    "materials": [["copper_ore", 2]],
    "steps": 1,
    "step_seconds": 5,
    "outputs": [
      {"kind": "xp", "amount": 15, "skill": "smithing"}
    ]
  },
  "bronze_arrow": {
    "type": "crafted",
    "quantity": 1,
    "materials": [["bronze_bar", 1], ["feather", 5]],
    "steps": 4,
    "step_seconds": 2,
    "outputs": [
      {"kind": "xp", "amount": 8, "skill": "fletching"},
      {"kind": "gp", "amount": 20}
    ]
  }
}
```

## Tech Stack

- **clap**: subcommand dispatch (get/make/xp/gp/import). For `make` and `get`, use clap to capture up to the item name, then pass remaining args (the `need`/`with`/`give` portion) as a raw trailing string to a hand-written tokenizer/parser. The DSL keyword syntax (positional + keyword-delimited) doesn't fit clap's flag model.
- **serde + serde_json**: serialization
- **Hand-written parser**: tokenize the DSL fragment (need/with/give/materials) into structured data
- No extra table formatting crates — just use println with manual alignment

## CLI Parsing Strategy

clap handles the subcommand and the first few positional args (quantity, item name). Everything after the item name is captured as a single trailing string (`trailing_var_arg` in clap or `allow_hyphen_values` + raw capture). A hand-written parser then interprets:
- `give N skill xp` → output entry
- `give N gp` → output entry  
- `need N 'item', N 'item'` → materials list
- `with N steps Ms` → steps and step duration

## Output Format

### `mel xp <skill>`
```
item               xp/sec    cost(s)   xp
bronze_arrow        1.429      5.6      8
copper_bar          1.500      1.0     15
iron_staff          1.393      9.3     39
```
Sorted by xp/sec descending.

### `mel gp`
```
item               gp/sec     cost(s)   gp
bronze_arrow        3.571      5.6      20
```
Sorted by gp/sec descending.

### `mel make 'item'`
Show:
- Item name, type (raw/crafted)
- If crafted: materials breakdown with individual costs, total material cost, craft time, total cost, per-unit cost
- All outputs (XP with skill, GP) with rates

## Requirements

1. Add dependencies to Cargo.toml: clap (with derive feature), serde, serde_json
2. Organize code into modules: parser, model, store, cost, output (or keep simple in fewer files if cleaner)
3. Implement the DSL parser robustly — handle spaces, quotes, commas
4. The cost calculator MUST detect circular dependencies and report them clearly
5. Error messages should be user-friendly (e.g., "unknown item: copper_ore, register it first with: mel get 'copper_ore' need <time>s")
6. Make sure `cargo build` and `cargo test` pass. Write basic tests for the cost calculator.
7. The `import` subcommand should exist but just print "import: not yet implemented" for now.

## Testing

Write unit tests for:
- Cost calculation with nested dependencies (raw → bar → arrow chain)
- Per-unit cost with quantity > 1
- Circular dependency detection
- XP/sec and GP/sec calculation accuracy
