use semver::Version;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    io::{self, BufRead},
};
fn main() {
    let file = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut graph = BTreeMap::<_, Vec<_>>::new();
    for s in file.lines() {
        let (name, v) = s.split_once(" v").unwrap();
        graph
            .entry(name)
            .or_default()
            .push(Version::parse(v).unwrap());
    }
    println!("crate,version,advisory,summary");
    for line in io::stdin().lock().lines() {
        let doc: Value = serde_json::from_str(&line.unwrap()).unwrap();
        if !doc["withdrawn"].is_null() {
            continue;
        }
        for r in doc["affected"].as_array().into_iter().flatten() {
            let name = r["package"]["name"].as_str().unwrap_or_default();
            let Some(versions) = graph.get(name) else {
                continue;
            };
            for v in versions {
                let mut flag = r["versions"]
                    .as_array()
                    .is_some_and(|list| list.iter().any(|t| *t == v.to_string()));
                for range in r["ranges"].as_array().into_iter().flatten() {
                    if range["type"] != "SEMVER" {
                        flag = true;
                        continue;
                    }
                    let mut active = false;
                    for event in range["events"].as_array().unwrap() {
                        for (k, s) in event.as_object().unwrap() {
                            let t = s.as_str().unwrap();
                            if t == "0" {
                                active = true;
                                continue;
                            }
                            let Ok(bound) = Version::parse(t) else {
                                flag = true;
                                continue;
                            };
                            match &**k {
                                "introduced" if v >= &bound => active = true,
                                "fixed" | "limit" if v >= &bound => active = false,
                                "last_affected" if v > &bound => active = false,
                                _ => (),
                            }
                        }
                    }
                    flag |= active;
                }
                if flag {
                    println!(
                        "{name},{v},{},{}",
                        doc["id"],
                        doc["summary"]
                            .as_str()
                            .unwrap_or("inspect record")
                            .replace([',', '\n', '"'], " ")
                    )
                }
            }
        }
    }
}
