use crate::model::Output;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Word(String),
    Number(f64),
    Seconds(f64),
    Comma,
}

pub struct GetParsed {
    pub seconds: f64,
}

pub struct MakeParsed {
    pub outputs: Vec<Output>,
    pub materials: Vec<(String, u64)>,
    pub steps: u64,
    pub step_seconds: f64,
}

/// Tokenize pre-split args into structured tokens.
pub fn tokenize_args(args: &[String]) -> Vec<Token> {
    let mut tokens = Vec::new();
    for arg in args {
        if arg == "," {
            tokens.push(Token::Comma);
            continue;
        }

        let body = arg.strip_suffix(',').unwrap_or(arg);
        let has_comma = arg.ends_with(',');

        if let Some(secs) = body.strip_suffix('s') {
            if let Ok(n) = secs.parse::<f64>() {
                tokens.push(Token::Seconds(n));
                if has_comma {
                    tokens.push(Token::Comma);
                }
                continue;
            }
        }

        if let Ok(n) = body.parse::<f64>() {
            tokens.push(Token::Number(n));
        } else {
            tokens.push(Token::Word(body.to_lowercase()));
        }

        if has_comma {
            tokens.push(Token::Comma);
        }
    }
    tokens
}

/// Extract optional quantity and item name from raw args.
/// Returns (quantity, item_name, remaining_args).
pub fn extract_qty_item(args: &[String]) -> Result<(u64, String, Vec<String>), String> {
    if args.is_empty() {
        return Err("missing item name".into());
    }

    let (qty, item, rest_start): (u64, String, usize) =
        if let Ok(n) = args[0].parse::<u64>() {
            if args.len() < 2 {
                return Err(format!("expected item name after quantity '{}'", args[0]));
            }
            (n, args[1].to_lowercase(), 2)
        } else {
            (1, args[0].to_lowercase(), 1)
        };

    let rest: Vec<String> = args[rest_start..].to_vec();
    Ok((qty, item, rest))
}

/// Parse the trailing args of `mel get`: "need <seconds>s"
pub fn parse_get(args: &[String]) -> Result<GetParsed, String> {
    let tokens = tokenize_args(args);
    let mut iter = tokens.iter().peekable();

    match iter.next() {
        Some(Token::Word(w)) if w == "need" => {}
        Some(_) => return Err("expected 'need' keyword".into()),
        None => return Err("expected 'need <seconds>s'".into()),
    }

    match iter.next() {
        Some(Token::Seconds(s)) => {
            if iter.next().is_some() {
                return Err("unexpected tokens after seconds value".into());
            }
            Ok(GetParsed { seconds: *s })
        }
        Some(_) => Err("expected seconds value like '3s'".into()),
        None => Err("expected seconds value like '3s'".into()),
    }
}

/// Parse the trailing args of `mel make`: "give ... need ... with ..."
pub fn parse_make(args: &[String]) -> Result<MakeParsed, String> {
    let tokens = tokenize_args(args);
    if tokens.is_empty() {
        return Err("expected make DSL: give ... need ... with ...".into());
    }

    let mut outputs: Vec<Output> = Vec::new();
    let mut materials: Vec<(String, u64)> = Vec::new();
    let mut steps: Option<u64> = None;
    let mut step_seconds: Option<f64> = None;

    let mut iter = tokens.iter().peekable();

    while iter.peek().is_some() {
        match iter.next().unwrap() {
            Token::Word(w) if w == "give" => {
                let amount = expect_number(&mut iter, "give")?;
                match iter.next() {
                    Some(Token::Word(w)) if w == "gp" => {
                        outputs.push(Output::Gp { amount });
                    }
                    Some(Token::Word(skill)) => {
                        match iter.next() {
                            Some(Token::Word(w)) if w == "xp" => {
                                outputs.push(Output::Xp {
                                    amount,
                                    skill: skill.clone(),
                                });
                            }
                            Some(_) => {
                                return Err(format!(
                                    "expected 'xp' after skill name '{}', got something else",
                                    skill
                                ));
                            }
                            None => {
                                return Err(format!(
                                    "expected 'xp' after skill name '{}'",
                                    skill
                                ));
                            }
                        }
                    }
                    Some(tok) => {
                        return Err(format!(
                            "expected skill name or 'gp' after give amount, got {:?}",
                            tok
                        ));
                    }
                    None => {
                        return Err(
                            "expected skill name or 'gp' after give amount".into()
                        );
                    }
                }
            }
            Token::Word(w) if w == "need" => {
                if !materials.is_empty() {
                    return Err("duplicate 'need' clause".into());
                }
                materials = parse_materials(&mut iter)?;
            }
            Token::Word(w) if w == "with" => {
                if steps.is_some() {
                    return Err("duplicate 'with' clause".into());
                }
                let s = expect_number_uint(&mut iter, "with")?;
                match iter.next() {
                    Some(Token::Word(w)) if w == "steps" => {}
                    Some(_) => return Err("expected 'steps' after step count".into()),
                    None => return Err("expected 'steps' after step count".into()),
                }
                let ss = expect_seconds(&mut iter, "with")?;
                steps = Some(s);
                step_seconds = Some(ss);
            }
            Token::Word(w) => {
                return Err(format!("unexpected keyword: '{}'", w));
            }
            other => {
                return Err(format!("unexpected token: {:?}", other));
            }
        }
    }

    if outputs.is_empty() {
        return Err("at least one 'give' clause is required".into());
    }
    if materials.is_empty() {
        return Err("a 'need' clause with materials is required".into());
    }

    Ok(MakeParsed {
        outputs,
        materials,
        steps: steps.ok_or("missing 'with N steps Ms' clause")?,
        step_seconds: step_seconds.ok_or("missing 'with N steps Ms' clause")?,
    })
}

fn parse_materials<'a>(
    iter: &mut std::iter::Peekable<impl Iterator<Item = &'a Token>>,
) -> Result<Vec<(String, u64)>, String> {
    let mut materials = Vec::new();

    loop {
        let qty = expect_number_uint(iter, "need")?;
        let name = match iter.next() {
            Some(Token::Word(w)) => w.clone(),
            Some(tok) => return Err(format!("expected material name, got {:?}", tok)),
            None => return Err("expected material name".into()),
        };
        materials.push((name, qty));

        match iter.peek() {
            Some(Token::Comma) => {
                iter.next();
            }
            Some(Token::Word(w)) if w == "give" || w == "need" || w == "with" => {
                break;
            }
            None => break,
            Some(other) => {
                return Err(format!(
                    "expected comma or keyword after material, got {:?}",
                    other
                ));
            }
        }
    }

    Ok(materials)
}

fn expect_number<'a>(
    iter: &mut std::iter::Peekable<impl Iterator<Item = &'a Token>>,
    context: &str,
) -> Result<f64, String> {
    match iter.next() {
        Some(Token::Number(n)) => Ok(*n),
        Some(Token::Seconds(s)) => Ok(*s),
        Some(other) => Err(format!(
            "expected number after '{}', got {:?}",
            context, other
        )),
        None => Err(format!("expected number after '{}'", context)),
    }
}

fn expect_number_uint<'a>(
    iter: &mut std::iter::Peekable<impl Iterator<Item = &'a Token>>,
    context: &str,
) -> Result<u64, String> {
    let n = expect_number(iter, context)?;
    Ok(n as u64)
}

fn expect_seconds<'a>(
    iter: &mut std::iter::Peekable<impl Iterator<Item = &'a Token>>,
    context: &str,
) -> Result<f64, String> {
    match iter.next() {
        Some(Token::Seconds(s)) => Ok(*s),
        Some(other) => Err(format!(
            "expected seconds value (like '5s') after '{}', got {:?}",
            context, other
        )),
        None => Err(format!("expected seconds value after '{}'", context)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_simple_get() {
        let args: Vec<String> = ["need", "3s"].map(String::from).to_vec();
        let tokens = tokenize_args(&args);
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::Word("need".into()));
        assert_eq!(tokens[1], Token::Seconds(3.0));
    }

    #[test]
    fn tokenize_with_comma() {
        let args: Vec<String> = ["copper_ore,", "5", "feather"]
            .map(String::from)
            .to_vec();
        let tokens = tokenize_args(&args);
        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[0], Token::Word("copper_ore".into()));
        assert_eq!(tokens[1], Token::Comma);
        assert_eq!(tokens[2], Token::Number(5.0));
        assert_eq!(tokens[3], Token::Word("feather".into()));
    }

    #[test]
    fn parse_get_valid() {
        let args: Vec<String> = ["need", "3s"].map(String::from).to_vec();
        let result = parse_get(&args).unwrap();
        assert_eq!(result.seconds, 3.0);
    }

    #[test]
    fn parse_get_missing_need() {
        let args: Vec<String> = ["3s"].map(String::from).to_vec();
        assert!(parse_get(&args).is_err());
    }

    #[test]
    fn parse_make_complete() {
        let args: Vec<String> = [
            "give", "15", "smithing", "xp", "need", "2", "copper_ore", "with", "1",
            "steps", "5s",
        ]
        .map(String::from)
        .to_vec();
        let result = parse_make(&args).unwrap();
        assert_eq!(result.outputs.len(), 1);
        assert_eq!(result.materials.len(), 1);
        assert_eq!(result.materials[0], ("copper_ore".into(), 2));
        assert_eq!(result.steps, 1);
        assert_eq!(result.step_seconds, 5.0);
    }

    #[test]
    fn parse_make_multi_output_multi_material() {
        let args: Vec<String> = [
            "give", "8", "fletching", "xp", "give", "20", "gp", "need", "1",
            "bronze_bar,", "5", "feather", "with", "4", "steps", "2s",
        ]
        .map(String::from)
        .to_vec();
        let result = parse_make(&args).unwrap();
        assert_eq!(result.outputs.len(), 2);
        assert_eq!(result.materials.len(), 2);
        assert_eq!(result.materials[0], ("bronze_bar".into(), 1));
        assert_eq!(result.materials[1], ("feather".into(), 5));
        assert_eq!(result.steps, 4);
        assert_eq!(result.step_seconds, 2.0);
    }

    #[test]
    fn extract_qty_item_basic() {
        let args: Vec<String> = ["copper_ore", "need", "3s"].map(String::from).to_vec();
        let (qty, item, rest) = extract_qty_item(&args).unwrap();
        assert_eq!(qty, 1);
        assert_eq!(item, "copper_ore");
        assert_eq!(rest.len(), 2);
    }

    #[test]
    fn extract_qty_item_with_qty() {
        let args: Vec<String> = ["1000", "iron_ore", "need", "5000s"]
            .map(String::from)
            .to_vec();
        let (qty, item, rest) = extract_qty_item(&args).unwrap();
        assert_eq!(qty, 1000);
        assert_eq!(item, "iron_ore");
        assert_eq!(rest.len(), 2);
    }
}
