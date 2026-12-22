use std::env;
use std::process;

use eml_integrator::eml::EmlDag;
use eml_integrator::parser::{parse_expr, InputFormat};
use eml_integrator::simplify::simplify_eml_dag;
use eml_integrator::{integrate_str, IntegrationReport};

fn print_usage() {
    eprintln!(
        "eml-integrator — Symbolic integration via Odrzywolek's universal EML operator eml(x,y) = exp(x) - ln(y)\n\
         \n\
         USAGE:\n\
           eml-integrator [integrate] \"<expr>\" [--format auto|mathematica|sympy|eml] [--json]\n\
           eml-integrator simplify    \"<expr>\" [--format auto|mathematica|sympy|eml]\n\
           eml-integrator to-eml      \"<expr>\" [--format auto|mathematica|sympy|eml]\n\
         \n\
         EXAMPLES:\n\
           eml-integrator \"Exp[x] / x\" --format mathematica\n\
           eml-integrator \"x * exp(x)\" --format sympy\n\
           eml-integrator \"1/log(x) - 1/log(x)**2\"\n\
           eml-integrator \"eml(eml(1, x), 1)\" --format eml"
    );
}

fn parse_format_flag(s: &str) -> InputFormat {
    match s.to_ascii_lowercase().as_str() {
        "auto" => InputFormat::Auto,
        "mathematica" | "mma" | "wl" => InputFormat::Mathematica,
        "sympy" | "py" | "python" => InputFormat::SymPy,
        "eml" => InputFormat::Eml,
        other => {
            eprintln!("Unknown --format '{}'; expected auto, mathematica, sympy, or eml", other);
            process::exit(2);
        }
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print_usage();
        return;
    }

    let mut mode = "integrate";
    let mut idx = 0usize;
    if matches!(args[0].as_str(), "integrate" | "simplify" | "to-eml") {
        mode = args[0].as_str();
        idx = 1;
    }

    let mut expr_input: Option<String> = None;
    let mut format = InputFormat::Auto;
    let mut json = false;

    while idx < args.len() {
        match args[idx].as_str() {
            "--format" | "-f" => {
                idx += 1;
                if idx >= args.len() {
                    eprintln!("Missing value after --format");
                    process::exit(2);
                }
                format = parse_format_flag(&args[idx]);
            }
            "--json" => {
                json = true;
            }
            arg if arg.starts_with('-') && expr_input.is_some() => {
                eprintln!("Unknown option '{}'", arg);
                process::exit(2);
            }
            arg => {
                if expr_input.is_none() {
                    expr_input = Some(arg.to_string());
                } else {
                    eprintln!("Unexpected extra argument '{}'", arg);
                    process::exit(2);
                }
            }
        }
        idx += 1;
    }

    let Some(expr_str) = expr_input else {
        eprintln!("Missing expression argument.");
        print_usage();
        process::exit(2);
    };

    match mode {
        "to-eml" => {
            let expr = match parse_expr(&expr_str, format) {
                Ok(e) => e,
                Err(err) => {
                    eprintln!("{}", err);
                    process::exit(1);
                }
            };
            let mut dag = EmlDag::new();
            let root = dag.compile_expr(&expr);
            println!("Input (SymPy)      : {}", expr.to_sympy());
            println!("Input (Mathematica): {}", expr.to_mathematica());
            println!("EML DAG Gates      : {} (depth = {})", dag.dag_gate_count(root), dag.depth(root));
            println!("EML Representation : {}", dag.format_eml(root, 32));
        }
        "simplify" => {
            let expr = match parse_expr(&expr_str, format) {
                Ok(e) => e,
                Err(err) => {
                    eprintln!("{}", err);
                    process::exit(1);
                }
            };
            let mut dag = EmlDag::new();
            let root = dag.compile_expr(&expr);
            match simplify_eml_dag(&dag, root) {
                Ok(simp) => {
                    let out = simp.to_expr();
                    println!("EML Input          : {}", dag.format_eml(root, 24));
                    println!("Simplified (SymPy) : {}", out.to_sympy());
                    println!("Simplified (MMA)   : {}", out.to_mathematica());
                }
                Err(err) => {
                    eprintln!("{}", err);
                    process::exit(1);
                }
            }
        }
        _ => {
            let report = match integrate_str(&expr_str, format) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{}", err);
                    process::exit(1);
                }
            };
            if json {
                match report {
                    IntegrationReport::DomainError { message } => {
                        println!(
                            "{{\"status\":\"DOMAIN_ERROR\",\"message\":\"{}\"}}",
                            json_escape(&message)
                        );
                    }
                    IntegrationReport::Integrable {
                        simplified_expr,
                        antiderivative_expr,
                        antiderivative_eml,
                        antiderivative_eml_dag_gates,
                        antiderivative_eml_depth,
                        dlx_tiles_used,
                        verified,
                        ..
                    } => {
                        println!(
                            "{{\"status\":\"ELEMENTARY_INTEGRABLE\",\"simplified_sympy\":\"{}\",\"simplified_mathematica\":\"{}\",\"antiderivative_sympy\":\"{}\",\"antiderivative_mathematica\":\"{}\",\"antiderivative_eml\":\"{}\",\"eml_dag_gates\":{},\"eml_depth\":{},\"dlx_tiles\":{},\"verified\":{}}}",
                            json_escape(&simplified_expr.to_sympy()),
                            json_escape(&simplified_expr.to_mathematica()),
                            json_escape(&antiderivative_expr.to_sympy()),
                            json_escape(&antiderivative_expr.to_mathematica()),
                            json_escape(&antiderivative_eml),
                            antiderivative_eml_dag_gates,
                            antiderivative_eml_depth,
                            dlx_tiles_used,
                            verified
                        );
                    }
                    IntegrationReport::NotIntegrable {
                        simplified_expr,
                        integrable_part_expr,
                        integrable_part_eml,
                        irreducible_kernel_expr,
                        obstructions,
                        verified,
                        ..
                    } => {
                        let obs_json = obstructions
                            .iter()
                            .map(|o| format!("\"{}\"", json_escape(&o.to_string())))
                            .collect::<Vec<_>>()
                            .join(",");
                        println!(
                            "{{\"status\":\"NOT_ELEMENTARY_INTEGRABLE\",\"simplified_sympy\":\"{}\",\"integrable_part_sympy\":\"{}\",\"integrable_part_mathematica\":\"{}\",\"integrable_part_eml\":\"{}\",\"irreducible_kernel_sympy\":\"{}\",\"irreducible_kernel_mathematica\":\"{}\",\"obstructions\":[{}],\"verified\":{}}}",
                            json_escape(&simplified_expr.to_sympy()),
                            json_escape(&integrable_part_expr.to_sympy()),
                            json_escape(&integrable_part_expr.to_mathematica()),
                            json_escape(&integrable_part_eml),
                            json_escape(&irreducible_kernel_expr.to_sympy()),
                            json_escape(&irreducible_kernel_expr.to_mathematica()),
                            obs_json,
                            verified
                        );
                    }
                }
                return;
            }

            match report {
                IntegrationReport::DomainError { message } => {
                    println!("Status             : DOMAIN_ERROR");
                    println!("Reason             : {}", message);
                }
                IntegrationReport::Integrable {
                    input_eml,
                    input_eml_dag_gates,
                    input_eml_depth,
                    simplified_expr,
                    antiderivative_expr,
                    antiderivative_eml,
                    antiderivative_eml_dag_gates,
                    antiderivative_eml_depth,
                    dlx_tiles_used,
                    verified,
                    ..
                } => {
                    println!("Status             : ELEMENTARY_INTEGRABLE");
                    println!(
                        "Input EML          : {}  [DAG gates={}, depth={}]",
                        input_eml, input_eml_dag_gates, input_eml_depth
                    );
                    println!("Simplified (SymPy) : {}", simplified_expr.to_sympy());
                    println!("Simplified (MMA)   : {}", simplified_expr.to_mathematica());
                    println!("Antideriv (SymPy)  : {}", antiderivative_expr.to_sympy());
                    println!("Antideriv (MMA)    : {}", antiderivative_expr.to_mathematica());
                    println!(
                        "Antideriv EML (DLX): {}  [DLX tiles={}, DAG gates={}, depth={}]",
                        antiderivative_eml,
                        dlx_tiles_used,
                        antiderivative_eml_dag_gates,
                        antiderivative_eml_depth
                    );
                    println!("Derivative Verified: {}", verified);
                }
                IntegrationReport::NotIntegrable {
                    input_eml,
                    input_eml_dag_gates,
                    input_eml_depth,
                    simplified_expr,
                    integrable_part_expr,
                    integrable_part_eml,
                    irreducible_kernel_expr,
                    obstructions,
                    verified,
                    ..
                } => {
                    println!("Status             : NOT_ELEMENTARY_INTEGRABLE");
                    println!(
                        "Input EML          : {}  [DAG gates={}, depth={}]",
                        input_eml, input_eml_dag_gates, input_eml_depth
                    );
                    println!("Simplified (SymPy) : {}", simplified_expr.to_sympy());
                    println!("Simplified (MMA)   : {}", simplified_expr.to_mathematica());
                    println!("Integrable Piece   : {}  (MMA: {})", integrable_part_expr.to_sympy(), integrable_part_expr.to_mathematica());
                    println!("Integrable EML     : {}", integrable_part_eml);
                    println!(
                        "Irreducible Kernel : ∫ ({}) dx  (MMA: {})",
                        irreducible_kernel_expr.to_sympy(),
                        irreducible_kernel_expr.to_mathematica()
                    );
                    for (i, obs) in obstructions.iter().enumerate() {
                        println!("Liouville Proof #{} : {}", i + 1, obs);
                    }
                    println!("Decomposition Check: {}", verified);
                }
            }
        }
    }
}
