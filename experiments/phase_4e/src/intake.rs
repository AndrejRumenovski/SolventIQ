use super::*;
use std::io::Read;
use calamine::{Reader,open_workbook_auto};
const SIG:&str="data/raw/phase_2/20672192";
pub fn ingest(d:&Data)->Result<()>{
 for file in fs::read_dir("data/raw/phase_4e")?{
 let path=file?.path();
 if path.extension().and_then(|s|s.to_str())!=Some("xlsx"){continue}
 let mut book=open_workbook_auto(&path)?;
 let sheet=book.worksheet_range("Sheet1")?;
 println!("{path:?} {:?} {:?}",sheet.start(),sheet.get_size());
 for (i,r) in sheet.rows().enumerate().take(80){println!("{i}: {}",r.iter().map(|x|x.to_string()).collect::<Vec<_>>().join("|"));}
 }
 let keys=d.mol.iter().map(|m|&m.key).collect::<Set<_>>();
 let mut ids=Map::new();let mut counts=Map::new();
 for r in csv::Reader::from_path(format!("{SIG}/sigma_profile_index.csv"))?.records(){
 let r=r?; if r[10].len()==27 && keys.contains(&r[10].to_owned()){ids.insert(r[0].to_string(),r[10].to_string());*counts.entry(r[10].to_string()).or_insert(0)+=1;}
 }
 let mut sigma=Map::new();
 let mut tar=tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(format!("{SIG}/sigma_profiles_main_raw.tar.gz"))?));
 let mut max:f64=0.;
 for entry in tar.entries()?{
 let mut f=entry?;
 let Some(key)=ids.get(f.path()?.file_stem().unwrap().to_str().unwrap()) else {continue};
 if counts[key]>1{continue}
 let mut s=String::new();f.read_to_string(&mut s)?;
 let mut l=s.lines();
 let h:serde_json::Value=serde_json::from_str(l.next().unwrap().strip_prefix("# meta: ").unwrap())?;
 let a=h["area [A^2]"].as_f64().unwrap();
 let v=h["volume [A^3]"].as_f64().unwrap();
 let mut sum=0.;let mut x=vec![a,v,a/v];x.resize(12,0.);
 let mut bins=0;
 for(i,line) in l.filter(|line|!line.starts_with('#')&&!line.trim().is_empty()).enumerate(){
 let mut p=line.split_whitespace();
 let z=p.next().unwrap().parse::<f64>()?*1000.;
 let w=p.next().unwrap().parse::<f64>()?/a;
 ensure!((z+25.-(i%51) as f64).abs()<1e-7 && w>=0.);
 bins+=1;sum+=w;x[3+i/51]+=w;x[6]+=w*z.abs();x[7]+=w*z*z;
 x[8]+=w*(z-8.4).max(0.);x[9]+=w*(-z-8.4).max(0.);
 x[10]+=w*(z-8.4).max(0.).powi(2);x[11]+=w*(-z-8.4).max(0.).powi(2);
 }
 ensure!(bins==153 && a>0.&&v>0.);
 max=max.max((sum-1.).abs());
 if (sum-1.).abs()<1e-4{ensure!(sigma.insert(key,x).is_none());}
 }
 println!("Sigma matches {} unique keys {} loaded {} max area discrepancy {}",ids.len(),counts.len(),sigma.len(),max);
 fs::write(format!("{TRACE}/sigma.json"),serde_json::to_vec(&sigma)?)?;
 Ok(())
}
