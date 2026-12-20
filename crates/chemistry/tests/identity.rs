use solventiq_chemistry::{candidate, features, graph, Material};
#[test]
fn malformed_or_unsupported() {
    for s in [
        "",
        "*",
        "-",
        "C(C)(C)(C)(C)C",
        "C1CC",
        "C..C",
        "CO.",
        "C C",
        "CO\u{0}",
        "CO\n",
    ] {
        assert!(graph(s).is_err(), "unexpectedly accepted {s:?}");
    }
}
#[test]
fn descriptors_and_connectivity() {
    let ethanol = features("CCO").unwrap();
    assert!((ethanol.descriptors[0] - 46.069).abs() < 0.05);
    assert_eq!(&ethanol.descriptors[1..4], &[3., 1., 1.]);
    assert!((ethanol.descriptors[4] - 20.23).abs() < 0.05);
    assert_eq!(graph("c1ccccc1").unwrap().bond_count(), 6);
    assert_eq!(candidate("CCO").unwrap(), candidate("OCC").unwrap());
    let reverse = features("OCC").unwrap();
    assert_eq!(ethanol.tanimoto(&reverse), 1.);
    assert!(ethanol.tanimoto(&features("N").unwrap()) < 1.);
    let serialized = serde_json::to_string(&ethanol).unwrap();
    assert_eq!(
        ethanol.tanimoto(&serde_json::from_str(&serialized).unwrap()),
        1.
    );
}
#[test]
fn stereoisomers_isotopes_and_species() {
    for (a, b) in [
        ("C[C@@H](O)Cl", "C[C@H](O)Cl"),
        ("C/C=C/C", "C/C=C\\C"),
        ("CN", "C[NH3+]"),
        ("CO", "CO.O"),
        ("CN", "CN.Cl"),
        ("C", "[13CH4]"),
        ("CC=O", "C=CO"),
    ] {
        assert_ne!(candidate(a).unwrap(), candidate(b).unwrap(), "{a} vs {b}");
    }
    assert_eq!(features("C[NH3+]").unwrap().descriptors[7], 1.);
}
#[test]
fn solid_context_required() {
    let form = Material {
        source: "A",
        input_smiles: "CCO",
        form: Some("I"),
    };
    assert_ne!(
        form,
        Material {
            form: None,
            ..form.clone()
        }
    );
    assert_ne!(
        form,
        Material {
            form: Some("II"),
            ..form.clone()
        }
    );
    assert_ne!(
        form,
        Material {
            source: "B",
            ..form.clone()
        }
    );
}
