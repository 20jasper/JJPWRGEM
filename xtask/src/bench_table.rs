use std::{
    cmp::Reverse,
    collections::BTreeMap,
    io::{self, BufRead},
};

use crate::{
    criterion::{Message, format_time},
    markdown::markdown_table,
};

fn parse_id(id: &str) -> Option<(&str, &str, &str)> {
    let mut parts = id.splitn(3, '/');
    let group = parts.next()?;
    let bench = parts.next()?;
    let param = parts.next()?;
    Some((group, bench, param))
}

fn format_size(bytes: &str) -> String {
    match bytes.parse::<u64>() {
        Ok(b) if b >= 1024 * 1024 => format!("{} MiB", b / (1024 * 1024)),
        Ok(b) if b >= 1024 => format!("{} KiB", b / 1024),
        Ok(b) => format!("{b} B"),
        Err(_) => bytes.to_owned(),
    }
}

fn format_throughput(bytes_per_iter: f64, ns: f64) -> String {
    let bytes_per_sec = bytes_per_iter / (ns / 1_000_000_000.0);
    let mib_per_sec = bytes_per_sec / (1024.0 * 1024.0);
    if mib_per_sec >= 1024.0 {
        format!("{:.2} GiB/s", mib_per_sec / 1024.0)
    } else {
        format!("{:.2} MiB/s", mib_per_sec)
    }
}

// group -> param -> bench -> (time_ns, bytes_per_iter)
type Benches = BTreeMap<String, (f64, Option<f64>)>;
type Params = BTreeMap<String, Benches>;
type Data = BTreeMap<String, Params>;

pub fn write_bench_table() -> anyhow::Result<()> {
    let data = parse_data(io::stdin().lock())?;
    print!("{}", render(&data));
    Ok(())
}

fn parse_data(input: impl BufRead) -> io::Result<Data> {
    let mut data: Data = BTreeMap::new();

    for line in input.lines() {
        let line = line?;
        let Ok(msg) = serde_json::from_str::<Message>(&line) else {
            continue;
        };
        let Message::BenchmarkComplete {
            id,
            typical,
            throughput,
        } = msg
        else {
            continue;
        };
        let Some((group, bench, param)) = parse_id(&id) else {
            continue;
        };
        let bytes = throughput.first().map(|t| t.per_iteration);
        data.entry(group.to_owned())
            .or_default()
            .entry(param.to_owned())
            .or_default()
            .insert(bench.to_owned(), (typical.estimate, bytes));
    }

    Ok(data)
}

fn render(data: &Data) -> String {
    let mut out = String::new();

    for (group, params) in data {
        out.push_str(&format!("\n## {group}\n"));
        for table in split_by_benches(params) {
            out.push_str(&format!("\n{}\n", render_table(&table)));
        }
    }

    out
}

fn split_by_benches(params: &Params) -> Vec<Vec<(&String, &Benches)>> {
    let mut tables: Vec<Vec<(&String, &Benches)>> = Vec::new();
    for (param, benches) in params {
        match tables
            .iter_mut()
            .find(|table| table[0].1.keys().eq(benches.keys()))
        {
            Some(table) => table.push((param, benches)),
            None => tables.push(vec![(param, benches)]),
        }
    }
    tables.sort_by_key(|table| Reverse(table[0].1.len()));
    tables
}

fn render_table(params: &[(&String, &Benches)]) -> String {
    // collect bench names sorted slowest -> fastest by mean time across params
    let mut bench_names: Vec<String> = params[0].1.keys().cloned().collect();
    bench_names.sort_by(|a, b| {
        let mean = |name: &str| {
            let (sum, count) = params
                .iter()
                .filter_map(|(_, benches)| benches.get(name).map(|&(ns, _)| ns))
                .fold((0.0, 0usize), |(s, n), ns| (s + ns, n + 1));
            if count == 0 { 0.0 } else { sum / count as f64 }
        };
        mean(b)
            .partial_cmp(&mean(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut header = vec![String::new()];
    let mut separator = vec![":--"];
    for bench in &bench_names {
        header.push(format!("`{bench}`"));
        separator.push(":--:");
    }

    let has_throughput = params
        .iter()
        .flat_map(|(_, benches)| benches.values())
        .any(|&(_, bytes)| bytes.is_some());

    let mut rows = Vec::new();
    for (param, benches) in params {
        let size = format_size(param);
        let mut time_row = vec![format!("time ({size})")];
        let mut throughput_row = vec![format!("throughput ({size})")];
        for bench in &bench_names {
            if let Some(&(ns, bytes)) = benches.get(bench) {
                time_row.push(format_time(ns, 2, " ", true));
                throughput_row.push(match bytes {
                    Some(bytes) => format_throughput(bytes, ns),
                    None => "—".to_owned(),
                });
            } else {
                time_row.push("—".to_owned());
                throughput_row.push("—".to_owned());
            }
        }
        rows.push(time_row);
        if has_throughput {
            rows.push(throughput_row);
        }
    }

    markdown_table(&header, &separator, &rows)
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete(id: &str, ns: f64) -> String {
        format!(r#"{{"reason":"benchmark-complete","id":"{id}","typical":{{"estimate":{ns}}}}}"#)
    }

    #[test]
    fn inputs_run_by_other_benches_get_their_own_table() {
        let input = [
            complete("deser/fast/canada", 1000.0),
            complete("deser/slow/canada", 2000.0),
            complete("deser/jsonc_b/commented", 3000.0),
            complete("deser/jsonc_a/commented", 4000.0),
            complete("deser/jsonc_b/tsconfig", 5000.0),
            complete("deser/jsonc_a/tsconfig", 6000.0),
            complete("deser/fast/twitter", 1000.0),
            complete("deser/slow/twitter", 2000.0),
        ]
        .join("\n");

        let out = render(&parse_data(input.as_bytes()).unwrap());

        assert_eq!(
            out,
            "
## deser

| | `slow` | `fast` |
|:--|:--:|:--:|
| time (canada) | 2.00 µs | 1.00 µs |
| time (twitter) | 2.00 µs | 1.00 µs |

| | `jsonc_a` | `jsonc_b` |
|:--|:--:|:--:|
| time (commented) | 4.00 µs | 3.00 µs |
| time (tsconfig) | 6.00 µs | 5.00 µs |
"
        );
    }
}
