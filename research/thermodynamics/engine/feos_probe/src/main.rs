//! Two labels for the same synthetic model fluid. This checks Gibbs symmetry only.
use feos::pcsaft::{PcSaft, PcSaftBinaryRecord, PcSaftParameters, PcSaftRecord};
use feos_core::{parameter::PureRecord, DensityInitialization, State};
use nalgebra::dvector;
use quantity::{BAR, KELVIN, MOL};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let records = [(), ()].map(|_| {
        PureRecord::with_association(
            Default::default(),
            50.,
            PcSaftRecord::new(2.0, 3.5, 250., 0., 0., None, None, None),
            vec![],
        )
    });
    let fluid = std::sync::Arc::new(PcSaft::new(PcSaftParameters::new_binary(
        records,
        Some(PcSaftBinaryRecord::new(0.)),
        vec![],
    )?));
    println!("T_K,P_bar,x1,ln_gamma1,ln_gamma2");
    for x in [0.01, 0.3, 0.5, 0.7, 0.99] {
        let state = State::new_npt(
            &fluid,
            275. * KELVIN,
            BAR,
            &dvector![x, 1. - x] * MOL,
            Some(DensityInitialization::Liquid),
        )?;
        let g = state.ln_symmetric_activity_coefficient()?;
        assert!(g.iter().all(|v| v.abs() < 1e-9));
        println!("275,1,{x},{},{}", g[0], g[1]);
    }
    Ok(())
}
