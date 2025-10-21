use core::f64;
use regex::Regex;
use std::io;
use std::time::Instant;

fn main() -> io::Result<()> {
    println!("Write your calcul : ");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    println!("you writed the number : {}", input);

    let start = Instant::now();

    let mut tokens_list: Vec<String> = Vec::new();
    let re = Regex::new(r"\d*\.\d+|\d+|[+\-*/()^]").unwrap();

    for cap in re.find_iter(&mut input) {
        tokens_list.push(cap.as_str().to_string());
    }
    // chercher a remplacer les moins
    let mut previous_token = String::new();
    let mut tokens: Vec<String> = Vec::new();
    for elem in &tokens_list {
        if elem == "-" && (previous_token.is_empty() || previous_token == "(") {
            tokens.push("-1".to_string());
            tokens.push("*".to_string());
        } else {
            tokens.push(elem.clone())
        }
        previous_token = elem.clone();
    }

    let mut a = 0.;
    let mut b = 0.;
    let mut op = String::new();
    let mut state: usize = 0;
    let mut result: f64 = 0.;

    let mut problem: usize = 0;

    loop {
        // println!(" your list is : {:?}", &tokens); // ma liste pour check

        // on check si le state a dépassé la liste et si jamais on le ramene 5x et si ça loop 5x sans rien faire on kill le calcul quelque chose s'est mal passé
        if state > tokens.len() {
            state = 0;
            problem += 1;
        }
        if problem > 5 {
            println!("Probleme de calcul");
            break;
        }

        if tokens.len() >= 3 {
            op = tokens[1 + state].clone();

            // faire les calculs prioritaire
            if (tokens[state + 1] == "*" || tokens[state + 1] == "/" || tokens[state + 1] == "^")
                && is_number(&tokens[state])
                && is_number(&tokens[state + 2])
            {
                a = tokens[0 + state].parse::<f64>().unwrap();
                b = tokens[2 + state].parse::<f64>().unwrap();
                let result = match op.as_str() {
                    "*" => a * b,
                    "/" => a / b,
                    "^" => a.powf(b),
                    _ => panic!("Unknown operator: {}", op),
                };

                tokens.splice(state..state + 3, vec![result.to_string()]);
                if state > 3 {
                    state -= 3;
                } else {
                    state = 0;
                }

                continue;
            }
            // fermer les parenthese avec 1 nombre dedans
            if tokens[state + 0] == "(" && tokens[state + 2] == ")" {
                result = tokens[1 + state].parse::<f64>().unwrap();
                tokens.splice(state..state + 3, vec![result.to_string()]);
                if state > 3 {
                    state -= 3;
                } else {
                    state = 0;
                }
                continue;
            }

            // faire les calculs si quelque chose apres ne nous en empeche pas
            if !tokens.get(state + 3).map_or(true, |t| t.is_empty()) {
                if is_number(&tokens[state])
                    && is_number(&tokens[state + 2])
                    && tokens[state + 3] != "*"
                    && tokens[state + 3] != "/"
                    && tokens[state + 3] != "^"
                {
                    a = tokens[0 + state].parse::<f64>().unwrap();
                    b = tokens[2 + state].parse::<f64>().unwrap();
                    let result = match op.as_str() {
                        "+" => a + b,
                        "-" => a - b,
                        "*" => a * b,
                        "/" => a / b,
                        "^" => a.powf(b),
                        _ => panic!("Unknown operator: {}", op),
                    };

                    tokens.splice(state..state + 3, vec![result.to_string()]);
                    if state > 3 {
                        state -= 3;
                    } else {
                        state = 0;
                    }
                    continue;
                }
                // ici on résout notre bloc si on est à la fin
            } else {
                a = tokens[0 + state].parse::<f64>().unwrap();
                b = tokens[2 + state].parse::<f64>().unwrap();
                let result = match op.as_str() {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => a / b,
                    "^" => a.powf(b),
                    _ => panic!("Unknown operator: {}", op),
                };

                tokens.splice(state..state + 3, vec![result.to_string()]);

                if state > 3 {
                    state -= 3;
                } else {
                    state = 0;
                }
                continue;
            }
        }
        // on arrete le calcul si il ne reste plus qu'un nombre et si c'est pas le cas on incrémente notre state pour aller voir plus loin
        if tokens.len() == 1 {
            result = tokens[0].parse::<f64>().unwrap();
            break;
        } else {
            state += 1;
            continue;
        }
    }

    let duration = start.elapsed();
    // Show results
    if problem > 5 {
        println!("No result calcul failed");
    } else {
        println!("Result: {}", result);
        println!("Elapsed time: {:.6?}", duration);
    }

    Ok(())
}

fn is_number(token: &str) -> bool {
    token.parse::<f64>().is_ok()
}
