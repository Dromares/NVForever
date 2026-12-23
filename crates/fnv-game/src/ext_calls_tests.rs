use std::path::{Path, PathBuf};

fn is_extender(module: &str) -> bool {
    module == "nvse" || module.starts_with("nvse_") || module == "ext_probes"
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The extender modules `line` names from the crate root (`crate::nvse_hud::…`, or in a
/// `crate::{…}` group on one line).
fn named(line: &str) -> Vec<String> {
    let code = line.split("//").next().unwrap_or_default();
    let word = |s: &str| s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>();
    let mut out = Vec::new();
    for (at, _) in code.match_indices("crate::") {
        let rest = &code[at + "crate::".len()..];
        match rest.strip_prefix('{') {
            Some(group) => out.extend(group.split(',').map(|part| word(part.trim()))),
            None => out.push(word(rest)),
        }
    }
    out.retain(|m| is_extender(m));
    out
}

/// The rules name no extender module by path but in `ext_calls.rs` (#9648): shared data
/// goes to `ext_state`, a reader to `live_reads`, a call to `EXTENDER`. Test code may.
#[test]
fn the_rules_name_no_extender_module() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let mut found = Vec::new();
    let mut read = 0;
    for path in files {
        let rel = path.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        let top = rel.split('/').next().unwrap().trim_end_matches(".rs");
        // The extender's own files (`ext_save` keeps its saves), the seam, and tests.
        if is_extender(top) || top == "ext_save" || top == "ext_calls" || rel.contains("test") {
            continue;
        }
        read += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            // An inline test module ends the file's rules.
            if line.starts_with("mod ") && line.ends_with('{') && line.contains("test") {
                break;
            }
            found.extend(named(line).into_iter().map(|m| format!("{rel}:{}: {m}", n + 1)));
        }
    }
    assert!(read > 100, "read only {read} files");
    assert!(found.is_empty(), "the rules name extender modules; see ext_calls.rs:\n{}", found.join("\n"));
}

#[test]
fn a_named_module_is_seen() {
    assert_eq!(named("let v = crate::nvse_hud::call(g);"), ["nvse_hud"]);
    assert_eq!(named("use crate::{game::menus, nvse_jip12::TextInput, Game};"), ["nvse_jip12"]);
    assert_eq!(named("use crate::ext_state::nvse_hud::HudState; // crate::nvse_hud"), Vec::<String>::new());
}
