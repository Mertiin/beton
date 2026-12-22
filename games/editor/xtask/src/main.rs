use serde_json::{json, Value};
use std::{
    collections::BTreeSet as Set,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TOOL: &str = "games/editor/xtask";
const USAGE:&str="node xtask.mjs status | index | capabilities | context GAME | impact [BASE] | plan GAME|--changed|--all [BASE] | verify GAME|--changed|--all [BASE] | handoff GAME SCOPE DONE CHECKS NEXT PENDING | resume [GAME] | report";
fn output(bin: &str, args: &[&str]) -> Result<String> {
    let o = Command::new(bin)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr)
            .chars()
            .take(500)
            .collect::<String>()
            .into());
    }
    Ok(String::from_utf8(o.stdout)?)
}
fn git(args: &[&str]) -> Result<String> {
    output("git", args)
}
fn files(args: &[&str]) -> Result<Set<String>> {
    Ok(git(args)?
        .split_terminator('\0')
        .map(String::from)
        .collect())
}
fn changes(base: &str) -> Result<(Set<String>, Set<String>)> {
    let sha = git(&[
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{base}^{{commit}}"),
    ])?;
    let mut changed = files(&[
        "diff",
        "--name-only",
        "--no-renames",
        "-z",
        sha.trim(),
        "--",
    ])?;
    let new = files(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    changed.extend(new.iter().cloned());
    Ok((changed, new))
}
fn packages() -> Result<Vec<Value>> {
    let m: Value = serde_json::from_str(&output(
        "cargo",
        &[
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--locked",
            "--offline",
        ],
    )?)?;
    let mut list = vec![];
    for p in m["packages"].as_array().ok_or("missing packages")? {
        let name = p["name"].as_str().ok_or("missing name")?;
        let dir = if name == "beton" {
            "crates/beton".to_string()
        } else {
            format!("games/{name}")
        };
        if !Path::new(p["manifest_path"].as_str().ok_or("missing path")?)
            .ends_with(format!("{dir}/Cargo.toml"))
        {
            return Err(format!("unmapped package {name}").into());
        }
        let tests: Vec<_> = p["targets"]
            .as_array()
            .ok_or("missing targets")?
            .iter()
            .filter(|t| t["kind"][0] == "test")
            .map(|t| &t["name"])
            .collect();
        let deps: Vec<_> = p["dependencies"]
            .as_array()
            .ok_or("missing dependencies")?
            .iter()
            .filter(|d| d["path"].is_string())
            .map(|d| &d["name"])
            .collect();
        list.push(json!({"name":name,"dir":dir,"tests":tests,"local_dependencies":deps,"web":Path::new(&dir).join("index.html").exists(),"inspection":p["features"]["inspection"].is_array(),"automation":p["features"]["automation"].is_array()}));
    }
    Ok(list)
}
fn package<'a>(list: &'a [Value], name: &str) -> Result<&'a Value> {
    list.iter()
        .find(|p| p["name"] == name)
        .ok_or_else(|| format!("unknown package {name}").into())
}
fn impact(list: &[Value], paths: &Set<String>) -> Value {
    let mut names = Set::new();
    let mut unknown = vec![];
    let mut shared = false;
    for f in paths {
        if f.starts_with("games/editor/xtask/") || f == "games/xtask.mjs" {
            names.insert("tool");
            continue;
        }
        if f.starts_with("crates/") || f == "Cargo.toml" || f == "Cargo.lock" {
            shared = true;
            continue;
        }
        if let Some(p) = list
            .iter()
            .find(|p| f.starts_with(&format!("{}/", p["dir"].as_str().unwrap())))
        {
            names.insert(p["name"].as_str().unwrap());
        } else if f.starts_with("games/MERIDIAN-") {
            names.insert("meridian");
        } else if !f.ends_with(".md") && f != "games/AI-workflow-audit.html" {
            unknown.push(f)
        }
    }
    if shared || !unknown.is_empty() {
        for p in list {
            names.insert(p["name"].as_str().unwrap());
        }
    }
    loop {
        let before = names.len();
        for p in list {
            if p["local_dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| names.contains(d.as_str().unwrap()))
            {
                names.insert(p["name"].as_str().unwrap());
            }
        }
        for group in [
            &["editor", "sample_game"][..],
            &["worms", "worms-lobby", "minesweeper"][..],
        ] {
            if group.iter().any(|n| names.contains(n)) {
                names.extend(group.iter().copied());
            }
        }
        if names.len() == before {
            break;
        }
    }
    json!({"packages":names,"shared":shared,"unknown_count":unknown.len(),"unknown_sample":unknown.iter().take(4).collect::<Vec<_>>(),"expanded":shared||!unknown.is_empty()})
}
fn plan(list: &[Value], scope: &str, base: &str) -> Result<Value> {
    let selection = match scope {
        "--changed" => impact(list, &changes(base)?.0),
        "--all" => {
            let mut all = vec!["tool"];
            all.extend(list.iter().map(|p| p["name"].as_str().unwrap()));
            json!({"packages":all})
        }
        "tool" => json!({"packages":["tool"]}),
        name => {
            package(list, name)?;
            json!({"packages":[name]})
        }
    };
    let mut checks = vec![];
    for item in selection["packages"].as_array().unwrap() {
        let name = item.as_str().unwrap();
        if name == "tool" {
            checks.push(json!({"package":name,"args":["test","--locked","--manifest-path","games/editor/xtask/Cargo.toml"]}));
            continue;
        }
        let p = package(list, name)?;
        let mut commands = vec![
            vec!["check", "--locked", "-p", name, "--all-targets"],
            vec!["test", "--locked", "-p", name],
        ];
        if name == "beton" {
            commands.push(vec![
                "test",
                "--locked",
                "-p",
                name,
                "--lib",
                "--features",
                "physics",
            ])
        }
        if name == "beton" || p["web"] == true {
            let mut web = vec![
                "check",
                "--locked",
                "-p",
                name,
                "--target",
                "wasm32-unknown-unknown",
            ];
            if name == "beton" {
                web.push("--lib")
            } else {
                web.extend(["--bin", name])
            }
            commands.push(web)
        }
        if name == "beton" && p["inspection"] == true {
            commands.push(vec![
                "test",
                "--locked",
                "-p",
                name,
                "--lib",
                "--features",
                "inspection",
            ]);
            commands.push(vec![
                "check",
                "--locked",
                "-p",
                name,
                "--lib",
                "--target",
                "wasm32-unknown-unknown",
                "--features",
                "inspection",
            ]);
        }
        if name == "beton" && p["automation"] == true {
            commands.push(vec![
                "test",
                "--locked",
                "-p",
                name,
                "--lib",
                "--features",
                "automation",
            ]);
            commands.push(vec![
                "check",
                "--locked",
                "-p",
                name,
                "--lib",
                "--target",
                "wasm32-unknown-unknown",
                "--features",
                "automation",
            ]);
        }
        if name == "editor" {
            for (key, feature) in [
                ("inspection", "beton/inspection"),
                ("automation", "beton/automation"),
            ] {
                if list.iter().any(|p| p["name"] == "beton" && p[key] == true) {
                    commands.push(vec![
                        "test",
                        "--locked",
                        "-p",
                        name,
                        "--features",
                        feature,
                        "--test",
                        "hot_reload",
                    ]);
                }
            }
        }
        for args in commands {
            checks.push(json!({"package":name,"args":args}));
        }
    }
    if checks.is_empty() {
        return Err("no executable checks selected; choose a package or tool".into());
    }
    Ok(json!({"selection":selection,"checks":checks}))
}
fn state() -> PathBuf {
    Path::new(TOOL).join("state")
}
fn save(kind: &str, v: &Value) -> Result<PathBuf> {
    let dir = state().join(kind);
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!(
        "{}-{}.json",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
        std::process::id()
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(&serde_json::to_vec_pretty(v)?)?;
    Ok(path)
}
fn latest(kind: &str, game: Option<&str>) -> Result<Value> {
    let dir = state().join(kind);
    if !dir.exists() {
        return Err("no saved entries".into());
    }
    let mut paths = fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();
    for path in paths
        .into_iter()
        .rev()
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
    {
        let v: Value = serde_json::from_slice(&fs::read(path)?)?;
        if game.is_none_or(|g| v["game"] == g) {
            return Ok(v);
        }
    }
    Err("no matching entry".into())
}
fn verify(plan: Value, rev: &str) -> Result<Value> {
    let mut results = vec![];
    let mut ok = true;
    let checks = plan["checks"].as_array().unwrap();
    for check in checks {
        let name = check["package"].as_str().unwrap();
        let args: Vec<_> = check["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let t = Instant::now();
        let out = Command::new("cargo")
            .args(&args)
            .env_remove("MINES_AUTO_JOIN")
            .env(
                "CARGO_TARGET_DIR",
                env::current_dir()?.join(TOOL).join("target/checks").join(
                    if plan["selection"]["packages"].as_array().unwrap().len() > 1 && name != "tool"
                    {
                        "workspace"
                    } else {
                        name
                    },
                ),
            )
            .output()?;
        let passed = out.status.success();
        let tests = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|s| {
                s.strip_prefix("test result: ok. ")?
                    .split_whitespace()
                    .next()?
                    .parse::<u64>()
                    .ok()
            })
            .sum::<u64>();
        results.push(json!({"package":name,"args":args,"success":passed,"exit":out.status.code(),"ms":t.elapsed().as_millis(),"passed_tests":tests,"output_bytes":out.stderr.len()+out.stdout.len()}));
        if !passed {
            ok = false;
            for stream in [&out.stdout, &out.stderr] {
                let s = String::from_utf8_lossy(stream);
                eprintln!(
                    "{}",
                    s.chars()
                        .skip(s.chars().count().saturating_sub(1200))
                        .collect::<String>()
                );
            }
            break;
        }
    }
    let report = json!({"revision":rev,"success":ok,"skipped":checks.len()-results.len(),"checks":results,"tokens":null,"cost":null,"scope":"local Cargo checks only"});
    let path = save("reports", &report)?;
    Ok(
        json!({"success":ok,"report":path,"completed":results.len(),"skipped":checks.len()-results.len(),"passed_tests":results.iter().map(|v|v["passed_tests"].as_u64().unwrap()).sum::<u64>()}),
    )
}

fn run(args: &[String]) -> Result<Value> {
    env::set_current_dir(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap(),
    )?;
    let a: Vec<_> = args.iter().map(String::as_str).collect();
    let rev = git(&["rev-parse", "HEAD"])?;
    let rev = rev.trim();
    let result = match a.as_slice() {
        ["status"] => {
            let (paths, new) = changes("HEAD")?;
            let src: Vec<_> = new
                .iter()
                .filter(|s| s.ends_with(".rs") || s.ends_with("Cargo.toml"))
                .collect();
            json!({"changed_including_new":paths.len(),"untracked":new.len(),"untracked_rust_or_manifest":src.len(),"sample":src.iter().take(6).collect::<Vec<_>>(),"impact":impact(&packages()?,&paths)})
        }
        ["index"] => json!(packages()?),
        ["capabilities"] => {
            let code = fs::read_to_string("crates/beton/src/lib.rs")?;
            let mut entries = vec![];
            let mut in_use = false;
            for line in code.lines() {
                if line.starts_with("pub use ") || in_use || line.starts_with("#[cfg(") {
                    entries.push(line.trim());
                    in_use = !line.ends_with(';') && !line.starts_with('#');
                }
            }
            json!({"source":"crates/beton/src/lib.rs","declarations":entries,"guide":"crates/beton/docs/README.md"})
        }
        ["context", name] => {
            let list = packages()?;
            let p = package(&list, name)?;
            let dir = p["dir"].as_str().unwrap();
            let refs: Vec<_> = [
                "README.md",
                "GAME.md",
                "DESIGN.md",
                "PLAN.md",
                "STATUS.md",
                "src/lib.rs",
                "src/main.rs",
                "Trunk.toml",
            ]
            .iter()
            .map(|f| format!("{dir}/{f}"))
            .filter(|f| Path::new(f).exists())
            .collect();
            let (paths, new) = changes("HEAD")?;
            let prefix = format!("{dir}/");
            let selected: Vec<_> = paths
                .iter()
                .filter(|s| s.starts_with(&prefix) && !s.starts_with("games/editor/xtask/"))
                .collect();
            let mut v = json!({"package":p,"references":refs,"local_changes":selected.len(),"untracked":selected.iter().filter(|s|new.contains(**s)).count(),"changed_sample":selected.iter().take(5).collect::<Vec<_>>(),"shared_changes":paths.iter().any(|s|s.starts_with("crates/")||s=="Cargo.lock"||s=="Cargo.toml"),"engine_guide":"crates/beton/docs/README.md"});
            if *name == "meridian" {
                v["design"] = json!(["PLAN", "GAPS", "SHIPS", "SYSTEMS", "TECH"]
                    .map(|s| format!("games/MERIDIAN-{s}.md")))
            }
            v
        }
        ["impact"] | ["impact", _] => impact(
            &packages()?,
            &changes(a.get(1).copied().unwrap_or("HEAD"))?.0,
        ),
        ["plan" | "verify", scope] | ["plan" | "verify", scope, _] => {
            if a.len() == 3 && *scope != "--changed" {
                return Err(USAGE.into());
            }
            let plan = plan(&packages()?, scope, a.get(2).copied().unwrap_or("HEAD"))?;
            if a[0] == "verify" {
                verify(plan, rev)?
            } else {
                plan
            }
        }
        ["handoff", game, scope, done, checks, next, pending] => {
            package(&packages()?, game)?;
            if a[2..].iter().any(|s| s.trim().is_empty() || s.len() > 600) {
                return Err("each field must be 1..600 bytes".into());
            }
            let entry = json!({"revision":rev,"game":game,"scope":scope,"done":done,"checks":checks,"next":next,"pending":pending});
            json!({"saved":save("handoffs",&entry)?})
        }
        ["resume"] | ["resume", _] => {
            let h = latest("handoffs", a.get(1).copied())?;
            json!({"revision_changed":h["revision"]!=rev,"review_worktree_before_continuing":true,"checkpoint":h})
        }
        ["report"] => latest("reports", None)?,
        _ => return Err(USAGE.into()),
    };
    Ok(json!({"command":a[0],"revision":rev,"result":result}))
}
fn main() {
    let start = Instant::now();
    let args: Vec<_> = env::args().skip(1).collect();
    let (mut value, code) = match run(&args) {
        Ok(v) => {
            let code = if v["result"]["success"] == false {
                1
            } else {
                0
            };
            (v, code)
        }
        Err(e) => (json!({"error":e.to_string()}), 2),
    };
    value["schema_version"] = json!(1);
    value["elapsed_ms"] = json!(start.elapsed().as_millis());
    println!("{value}");
    std::process::exit(code)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<Value> {
        ["beton","meridian","burrow","editor","sample_game"].iter().map(|n|json!({"name":n,"dir":format!("games/{n}"),"web":*n=="meridian","local_dependencies":[]})).collect()
    }
    fn affected(s: &str) -> Value {
        impact(&sample(), &Set::from([s.to_string()]))["packages"].clone()
    }
    #[test]
    fn one_game() {
        assert_eq!(affected("games/meridian/src/main.rs"), json!(["meridian"]));
    }
    #[test]
    fn shared_changes_expand() {
        assert_eq!(
            affected("crates/beton/src/lib.rs")
                .as_array()
                .unwrap()
                .len(),
            5
        );
    }
    #[test]
    fn unknown_expands() {
        assert_eq!(affected("scripts/new.sh").as_array().unwrap().len(), 5);
    }
    #[test]
    fn editor_pair() {
        assert_eq!(
            affected("games/editor/src/lib.rs"),
            json!(["editor", "sample_game"])
        );
    }
    #[test]
    fn tool_is_separate() {
        assert_eq!(affected("games/editor/xtask/src/main.rs"), json!(["tool"]));
        assert_eq!(affected("games/xtask.mjs"), json!(["tool"]));
    }
    #[test]
    fn automation_adds_native_web_and_plugin_checks() {
        let mut list = sample();
        list[0]["automation"] = json!(true);
        let plan = plan(&list, "--all", "HEAD").unwrap();
        let checks: Vec<_> = plan["checks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|check| check["args"].to_string().contains("automation"))
            .collect();
        assert_eq!(checks.len(), 3);
        assert_eq!(checks[0]["args"][0], "test");
        assert!(checks[1]["args"]
            .to_string()
            .contains("wasm32-unknown-unknown"));
        assert_eq!(checks[2]["package"], "editor");
        assert!(checks[2]["args"].to_string().contains("hot_reload"));
    }
    #[test]
    fn editor_checks_reload_with_and_without_inspection() {
        let mut list = sample();
        let baseline = plan(&list, "editor", "HEAD").unwrap();
        list[0]["inspection"] = json!(true);
        let expanded = plan(&list, "editor", "HEAD").unwrap();
        let checks = expanded["checks"].as_array().unwrap();
        assert_eq!(&checks[..2], baseline["checks"].as_array().unwrap());
        assert_eq!(
            checks[2]["args"],
            json!([
                "test",
                "--locked",
                "-p",
                "editor",
                "--features",
                "beton/inspection",
                "--test",
                "hot_reload"
            ])
        );
    }
    #[test]
    fn inspection_is_additive_only_when_present() {
        let mut list = sample();
        let baseline = plan(&list, "beton", "HEAD").unwrap();
        list[0]["inspection"] = json!(true);
        let expanded = plan(&list, "beton", "HEAD").unwrap();
        let checks = expanded["checks"].as_array().unwrap();
        assert_eq!(checks.len(), 6);
        assert_eq!(&checks[..4], baseline["checks"].as_array().unwrap());
        assert_eq!(checks[4]["args"][0], "test");
        assert!(checks[5].to_string().contains("wasm32"));
        assert!(checks[4..]
            .iter()
            .all(|c| c.to_string().contains("inspection")));
    }
    #[test]
    fn web_plan() {
        let p = plan(&sample(), "meridian", "HEAD").unwrap();
        assert_eq!(p["checks"].as_array().unwrap().len(), 3);
        assert!(p["checks"][2].to_string().contains("wasm32"));
    }
    #[test]
    fn missing_fails() {
        assert!(plan(&sample(), "missing", "HEAD").is_err());
    }
    #[test]
    fn docs_only() {
        assert_eq!(affected("README.md"), json!([]));
    }
}
