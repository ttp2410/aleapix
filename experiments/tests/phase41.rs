use std::{fs, process::Command};

#[test]
fn deterministic_panel_and_budget_enforcement() {
    let root = std::env::temp_dir().join(format!("aleapix41-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for i in 0..4 {
        fs::write(
            root.join(format!("sample-{i}.rgb")),
            vec![u8::from(i == 3); 12288],
        )
        .unwrap();
    }
    let mut runs = vec![];
    for run in ["one", "two"] {
        let out = root.join(run);
        let status = Command::new(env!("CARGO_BIN_EXE_aleapix-experiments"))
            .args(["phase41", "panel"])
            .arg(&root)
            .args(["sample", "4", "64", "3", "41000"])
            .arg(&out)
            .status()
            .unwrap();
        assert!(status.success());
        let read = |name: &str| fs::read_to_string(out.join(name)).unwrap();
        let min = read("workers")
            .split(',')
            .next()
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let sizes = read("profiles")
            .lines()
            .map(|line| line.split(',').nth(1).unwrap().parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        let mut decisions = vec![];
        for row in read("choices").lines() {
            let fields = row.split(',').collect::<Vec<_>>();
            if fields[1] != "frontier" && !fields[3].is_empty() {
                let pct = fields[2].parse::<usize>().unwrap();
                assert!(sizes[fields[3].parse::<usize>().unwrap()] <= min * (100 + pct) / 100);
            }
            decisions.push(fields[..5].join(","));
        }
        assert!(decisions.len() >= 450);
        runs.push(decisions);
    }
    assert_eq!(runs[0], runs[1]);
    fs::remove_dir_all(root).unwrap();
}
