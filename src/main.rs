mod engine;

use engine::SuspectEngine;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut raw_engine = "native".to_string();
    let mut gpu = "RTX-4070".to_string();
    let mut frame_gen = true;
    let mut ultrawide = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--engine" if i + 1 < args.len() => { i += 1; raw_engine = args[i].clone(); }
            "--gpu" if i + 1 < args.len() => { i += 1; gpu = args[i].clone(); }
            "--frame-gen" if i + 1 < args.len() => { i += 1; frame_gen = args[i] != "off"; }
            "--ultrawide" => ultrawide = true,
            _ => {}
        }
        i += 1;
    }

    let selected = SuspectEngine::parse(&raw_engine, &gpu);
    println!("{{");
    println!("  \"launcher\": \"Suspect\",");
    println!("  \"version\": \"v3.2.0\",");
    println!("  \"gpu\": \"{}\",", gpu);
    println!("  \"selectedEngine\": \"{}\",", selected.label());
    println!("  \"frameGeneration\": {},", frame_gen);
    println!("  \"ultrawideSupport\": {}", ultrawide);
    println!("}}");
}
