use arrow_array::{Array, Float64Array};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use solventiq_data::{archives::inspect, ingest, thermoml::Article};
use std::{fs, fs::File, io::Write};
use tempfile::tempdir;
const PURE:&str="SMILES_Solute,Temperature_K,Solubility(mole_fraction),Source,SMILES_Solvent,solid_form_label\n";
const MIX:&str="SMILES_Solute,Temperature_K,Solubility(mole_fraction),Source,SMILES_Solvent1,SMILES_Solvent2,Fraction_Solvent1,Fraction_Solvent2,Fraction_Type,IsPureSolventEndpoint\n";
#[test]
fn provenance_quarantine_resumption_and_corruption() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("test.csv");
    let out = dir.path().join("out");
    let bad = dir.path().join("bad");
    let row = "NC,295,0.0123456789012345,10.1111/one,O,\n";
    fs::write(
        &path,
        format!("{PURE}{row}NC,3,NaN,10.1111/one,O,A\n{row}short,row\n"),
    )?;
    let go = || ingest(&path, &out, &bad, 2);
    let (run, reused) = go()?;
    assert_eq!(
        (run.accepted, run.rejected, run.duplicates, reused),
        (2, 2, 1, 0)
    );
    let key = format!("v1-2-{}", run.input.sha256);
    let q = bad.join(&key).join("0000000001.jsonl");
    let quarantine: serde_json::Value = serde_json::from_reader(File::open(q)?)?;
    assert_eq!(quarantine["record"], 2);
    let p = out.join(&key).join("0000000001.parquet");
    let batch = ParquetRecordBatchReaderBuilder::try_new(File::open(&p)?)?
        .build()?
        .next()
        .unwrap()?;
    assert_eq!(batch.num_rows(), 1);
    assert!(batch.column_by_name("pure_endpoint").unwrap().is_null(0));
    let x = batch
        .column_by_name("x_solute")
        .unwrap()
        .as_any()
        .downcast_ref::<Float64Array>()
        .unwrap()
        .value(0);
    assert_eq!(x, 0.0123456789012345);
    assert_eq!(go()?.1, 2);
    fs::write(&p, "damaged")?;
    assert_eq!(go()?.1, 1);
    run.parts[0].parquet.verify(&p)?;
    fs::write(&path, format!("{PURE}{row}"))?;
    assert_eq!(go()?.1, 0);
    Ok(())
}

#[test]
fn invalid_compositions_and_headers() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let p = dir.path().join("m.csv");
    let go = || ingest(&p, &dir.path().join("out"), &dir.path().join("bad"), 1);
    let mut s = MIX.to_owned();
    for rest in [
        "0,1,mole,True",
        "0.125,0.875,mass,False",
        "0.5,0.6,mole,False",
        "0,1,mole,False",
        "0.1,0.9,volume,False",
        "-0.1,1.1,mass,False",
    ] {
        s.push_str(&format!("C,298,0.4,10.1111/one,O,CO,{rest}\n"));
    }
    fs::write(&p, s)?;
    let (run, _) = go()?;
    assert_eq!((run.accepted, run.rejected, run.endpoints), (2, 4, 1));
    fs::write(&p, "Source,Source\na,b\n")?;
    assert!(go().is_err());
    fs::write(&p, PURE)?;
    assert!(go().is_err());
    Ok(())
}
#[test]
fn equivalent_numeric_projections() -> anyhow::Result<()> {
    let xml=b"<DataReport xmlns=\"http://www.iupac.org/namespaces/ThermoML\"><Citation><sDOI>test</sDOI></Citation><PureOrMixtureData><nPureOrMixtureDataNumber>1</nPureOrMixtureDataNumber><NumValues><PropertyValue><nPropNumber>3</nPropNumber><nPropValue>2e-3</nPropValue></PropertyValue></NumValues></PureOrMixtureData></DataReport>";
    let json=br#"{"Citation":{"sDOI":"test"},"PureOrMixtureData":[{"nPureOrMixtureDataNumber":1,"NumValues":[{"PropertyValue":[{"nPropNumber":3,"nPropValue":0.002}]}]}]}"#;
    let article = Article::read(&xml[..], true)?;
    assert_eq!(article, Article::read(&json[..], false)?);
    assert_eq!(article.blocks[0].rows[0].values[0].value, 0.002);
    assert!(Article::read(&xml[..xml.len() - 3], true).is_err());
    assert!(Article::read(&json[..30], false).is_err());
    Ok(())
}
#[test]
fn archive_inspection() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let p = dir.path().join("archive.zip");
    let mut z = zip::ZipWriter::new(File::create(&p)?);
    z.start_file("folder/one.txt", zip::write::SimpleFileOptions::default())?;
    z.write_all(b"abc")?;
    z.finish()?;
    let mut entries = vec![];
    inspect(&p, |m| {
        entries.push(m);
        Ok(())
    })?;
    assert_eq!(entries[0].bytes, 3);
    assert_eq!(
        entries[0].sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert!(!dir.path().join("folder").exists());
    Ok(())
}
#[test]
fn derived_activity_table_is_ineligible() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let p = dir.path().join("derived.csv");
    fs::write(
        &p,
        format!("{},gamma\nC,297,0.1,test,O,A,1.1\n", PURE.trim_end()),
    )?;
    let result = ingest(&p, &dir.path().join("out"), &dir.path().join("bad"), 8);
    assert!(result.unwrap_err().to_string().contains("derived activity"));
    Ok(())
}
