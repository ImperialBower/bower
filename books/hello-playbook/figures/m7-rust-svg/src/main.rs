//! Write every state of both figures: `pk-figures <data-dir> <out-dir>`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use pk_figures::{Gate, Ranges, gate, range_grid};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [data, out] = args.as_slice() else {
        eprintln!("usage: pk-figures <data-dir> <out-dir>");
        return ExitCode::FAILURE;
    };
    match run(Path::new(data), Path::new(out)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pk-figures: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(data: &Path, out: &Path) -> Result<(), Box<dyn Error>> {
    let g: Gate = serde_json::from_str(&fs::read_to_string(data.join("gate.json"))?)?;
    let r: Ranges = serde_json::from_str(&fs::read_to_string(data.join("ranges.json"))?)?;
    fs::create_dir_all(out)?;
    for s in &g.states {
        fs::write(out.join(format!("gate-{s}.svg")), gate(&g, s))?;
    }
    for v in &r.views {
        fs::write(
            out.join(format!("grid-{}.svg", v.id)),
            range_grid(&r, &v.id, None),
        )?;
    }
    Ok(())
}
