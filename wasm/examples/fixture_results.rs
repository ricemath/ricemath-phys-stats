//! Emit native numbered-call results for independent language binding replays.
use core::ffi::CStr;
use ricemath_phys_stats::Float;
use ricemath_phys_stats_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn replay<T: Float>(
    text: &str,
    kind: &str,
    details: bool,
    out: &mut impl Write,
) -> Result<usize, String> {
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let [function, label, args, index, error, _, _, _, _] = columns.as_slice() else {
            return Err(format!("bad fixture row: {line}"));
        };
        let id = FUNCTION_NAMES
            .iter()
            .position(|name| name.to_bytes() == function.as_bytes())
            .ok_or_else(|| format!("unknown fixture function {function}"))?;
        let id = u32::try_from(id).map_err(|e| e.to_string())?;
        let args = args
            .split(',')
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut values = Vec::new();
        let (status, field) = match call::<T>(id, &args, &mut values) {
            Ok(()) if *error == "-" => (0, "-".to_string()),
            Err(Fault::Core(fault)) => {
                let detail = fault.detail();
                let bytes = detail.field.map(|c| u8::from_ne_bytes(c.to_ne_bytes()));
                let field = CStr::from_bytes_until_nul(&bytes)
                    .map_err(|e| e.to_string())?
                    .to_str()
                    .map_err(|e| e.to_string())?;
                let expected = error.strip_prefix("InvalidInput:");
                if !(expected.is_some_and(|name| detail.code & 255 == 1 && name == field)
                    || (*error == "NoValue" && detail.code & 255 == 2))
                {
                    return Err(format!(
                        "{kind} {function} {label}: expected {error}, got {fault:?}"
                    ));
                }
                if details {
                    let reason_bytes = detail.reason.map(|c| u8::from_ne_bytes(c.to_ne_bytes()));
                    let reason = CStr::from_bytes_until_nul(&reason_bytes)
                        .map_err(|e| e.to_string())?
                        .to_str()
                        .map_err(|e| e.to_string())?;
                    writeln!(
                        out,
                        "D\t{kind}\t{id}\t{label}:{index}\t{}\t{}\t{reason}\t{}\t{:016x}\t{:016x}\t{:016x}\t{:016x}\t{:016x}",
                        detail.code,
                        if field.is_empty() { "-" } else { field },
                        detail.set,
                        detail.expected,
                        detail.found,
                        detail.index,
                        detail.expected_value.to_bits(),
                        detail.found_value.to_bits()
                    )
                    .map_err(|e| e.to_string())?;
                    count += 1;
                    continue;
                }
                (
                    detail.code,
                    if field.is_empty() { "-" } else { field }.into(),
                )
            }
            result => {
                return Err(format!(
                    "{kind} {function} {label}: expected {error}, got {result:?}"
                ));
            }
        };
        if details {
            continue;
        }
        writeln!(
            out,
            "R\t{kind}\t{id}\t{label}:{index}\t{}\t{}\t{status}\t{field}",
            bits(&args),
            bits(&values)
        )
        .map_err(|e| e.to_string())?;
        count += 1;
    }
    Ok(count)
}

fn run() -> Result<(), String> {
    // The default eight-column stream remains shared by existing binding replays.
    let details = std::env::args()
        .nth(1)
        .is_some_and(|arg| arg == "--details");
    let mut out = io::BufWriter::new(io::stdout().lock());
    let f64_rows = replay::<f64>(
        include_str!("../../tests/fixtures/cases.tsv"),
        "f64",
        details,
        &mut out,
    )?;
    let f32_rows = replay::<f32>(
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        "f32",
        details,
        &mut out,
    )?;
    writeln!(out, "END {}", f64_rows + f32_rows).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
