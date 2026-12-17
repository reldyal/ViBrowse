use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/32x32.png");
    println!("cargo:rerun-if-changed=icons/128x128.png");
    println!("cargo:rerun-if-changed=locales");

    generate_locales();

    tauri_build::build()
}

fn generate_locales() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("generated_locales.rs");

    let mut entries_code = String::new();
    let locales_dir = Path::new("locales");

    if let Ok(entries) = fs::read_dir(locales_dir) {
        let mut files: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();

        files.sort();

        for path in files {
            if let (Some(lang), Ok(content)) = (
                path.file_stem().and_then(|s| s.to_str()),
                fs::read_to_string(&path),
            ) {
                let minified = minify_json(&content);
                let autonym = extract_autonym(&minified).unwrap_or_else(|| lang.to_uppercase());

                entries_code.push_str(&format!(
                    "    (\"{}\", r###\"{}\"###, r###\"{}\"###),\n",
                    lang, autonym, minified
                ));
            }
        }
    }

    let generated = format!(
        "/// Tuple: (kode_bahasa, nama_bahasa_asli, json_terkompresi)\npub static LOCALES: &[(&str, &str, &str)] = &[\n{}];\n",
        entries_code
    );

    fs::write(dest_path, generated).unwrap();
}

fn extract_autonym(minified_json: &str) -> Option<String> {
    let marker = "\"_meta.name\":\"";
    let start = minified_json.find(marker)? + marker.len();
    let rest = &minified_json[start..];
    let mut out = String::new();
    let mut escape = false;

    for c in rest.chars() {
        if escape {
            out.push(c);
            escape = false;
            continue;
        }
        if c == '\\' {
            escape = true;
            continue;
        }
        if c == '"' {
            return Some(out);
        }
        out.push(c);
    }
    None
}

fn minify_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_string = false;
    let mut escape = false;

    for c in input.chars() {
        if escape {
            out.push(c);
            escape = false;
            continue;
        }
        if c == '\\' && in_string {
            out.push(c);
            escape = true;
            continue;
        }
        if c == '"' {
            in_string = !in_string;
            out.push(c);
            continue;
        }
        if in_string || !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}