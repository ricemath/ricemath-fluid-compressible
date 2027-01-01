//! The coverage test of the number forms: each form of `docs/number-forms.tsv` is in the C header and
//! in the generated test, or the page says why it is not there.
use std::fs;
use std::path::Path;

fn read(path: &str) -> Result<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"))
}

fn headers() -> Result<String, String> {
    [
        "ricemath_fluid_compressible",
        "ricemath_fluid_compressible_nozzle_pipeline",
        "ricemath_fluid_compressible_pipe_flow",
        "ricemath_fluid_compressible_x28",
        "ricemath_fluid_compressible_number_forms",
    ]
    .iter()
    .map(|name| read(&format!("capi/include/{name}.h")))
    .collect()
}

fn c_name(function: &str, text: &str) -> String {
    let plain = format!("rm_comp_{function}(");
    if text.contains(&plain) || text.contains(&format!("rm_comp_{function}##")) {
        format!("rm_comp_{function}")
    } else {
        format!("rm_comp_nozzle_{function}")
    }
}

#[test]
fn each_form_of_the_list_is_there_or_the_page_says_why_not() -> Result<(), String> {
    let list = read("docs/number-forms.tsv")?;
    let header = headers()?;
    let tests = read("capi/tests/number_forms.rs")?;
    let page = read("docs/c-api.md")?;
    let mut missing = Vec::new();
    for line in list.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let (function, f32_form, ratio) = (cells[1], cells[3], cells[5]);
        let name = c_name(function, &header);
        if f32_form != "-"
            && !header.contains(&format!("{name}_f32("))
            && !header.contains(&format!("{name}_f32##"))
        {
            missing.push(format!("{name}_f32"));
        }
        if ratio == "-" {
            if !page.contains(function) {
                missing.push(format!("{function}: the page does not name it"));
            }
            continue;
        }
        for form in ["ratio", "i64"] {
            if !header.contains(&format!("{name}_{form}(")) {
                missing.push(format!("{name}_{form} is not in the header"));
            }
            if !tests.contains(&format!("number_forms::{name}_{form}(")) {
                missing.push(format!("{name}_{form} has no test call"));
            }
        }
    }
    assert!(missing.is_empty(), "missing forms: {missing:?}");
    Ok(())
}
