use anyhow::{bail, ensure, Result};
use solventiq_workbench::*;
use std::{path::Path, sync::Arc};
mod desktop;
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice(){
 []=>desktop::launch(None),
 [cmd,input] if cmd=="open"=>desktop::launch(Some(store::open(Path::new(input))?)),
 [cmd,out] if cmd=="demo"=>batch(Project::demo(),out),
 [cmd,input,out] if cmd=="analyze"=>batch(store::open(Path::new(input))?,out),
 [cmd,input,out] if cmd=="benchmark"=>{let mut p=Project::demo();p.sources=vec![Table::read(store::import(Path::new(input))?)?.source];batch(p,out)},
 _=>bail!("Usage: solventiq-workbench [open SNAPSHOT | demo OUT_DIR | analyze SNAPSHOT OUT_DIR | benchmark SYNTHETIC_CSV OUT_DIR]")
 }
}
fn batch(p: Project, out: &str) -> Result<()> {
    let dir = Path::new(out);
    ensure!(
        dir.is_dir() && !dir.is_symlink(),
        "Choose an existing private directory"
    );
    let t = std::time::Instant::now();
    let a = Arc::new(analyze(&p)?);
    let calc = t.elapsed();
    store::save(dir, &p, Some(a.clone()), "review")?;
    let start = t.elapsed();
    let name = report::export(dir, &p, &a)?;
    println!(
        "{}    analysis_us={}   save_us={}   reports_us={}",
        name,
        calc.as_micros(),
        (start - calc).as_micros(),
        (t.elapsed() - start).as_micros()
    );
    Ok(())
}
