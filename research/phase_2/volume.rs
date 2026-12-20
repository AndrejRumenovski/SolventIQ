use rayon::prelude::*;
use steric_x::geometry::{sphere_union_volume,AtomicSphere,ContinuousVolumeMethod};
fn main(){
let raw=std::fs::read_to_string("data/processed/phase_2/geometry.jsonl").unwrap();
let rows: Vec<_>=raw.lines().collect::<Vec<_>>().par_iter().filter_map(|row|{
let (s,status,sets):(String,String,Vec<(f64,Vec<[f64;4]>)>)=serde_json::from_str(row).unwrap();
if status!="ok"{return None}
let mut total=[0.;6];let mut sw=0.;
for (e,atoms) in &sets{
 let mut center=[0.;3]; for a in atoms{for k in 0..3{center[k]+=a[k]/atoms.len() as f64;}}
 let balls:Vec<_>=atoms.iter().map(|a|AtomicSphere{center:[a[0],a[1],a[2]],radius:a[3]}).collect();
 let distances:Vec<_>=balls.iter().map(|b|(0..3).map(|i|(center[i]-b.center[i]).powi(2)).sum::<f64>().sqrt()+b.radius).collect();
 let radius=distances.iter().copied().fold(0.,f64::max);
 let volume=|r,subdivisions| sphere_union_volume(AtomicSphere{center,radius:r},&balls,ContinuousVolumeMethod::MidpointSlices{subdivisions}).unwrap().volume_angstrom3;
 let v=volume(radius,96); let w=(-e/(0.00198720425864083*298.15)).exp();
 for (x,y) in total.iter_mut().zip([v,v*v,volume(3.5,96),radius,v/radius.powi(3),(v-volume(radius,48)).abs()]){*x+=w*y;}
 sw+=w;
}
for a in &mut total{*a/=sw;}
total[1]=(total[1]-total[0].powi(2)).max(0.).sqrt();
Some((s,sets.len(),total))
}).collect();
let mut out=csv::Writer::from_path("research/phase_2/steric.csv").unwrap();
out.write_record(["raw","conformers","v_A3","v_sd","inner_A3","r_A","compact","grid_diff"]).unwrap();
for r in rows{out.serialize(r).unwrap();}
}
