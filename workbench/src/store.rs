use super::*;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use time::OffsetDateTime;
const CAP: usize = 96 * 1024 * 1024;
pub fn stamp() -> String {
    OffsetDateTime::now_utc()
        .format(time::macros::format_description!(
            "[year][month][day]-[hour][minute][second]-[subsecond digits:9]"
        ))
        .unwrap()
}
pub fn library() -> Result<PathBuf> {
    let dir = if let Some(p) = std::env::var_os("SOLVENTIQ_HOME") {
        PathBuf::from(p)
    } else {
        PathBuf::from(
            std::env::var_os(if cfg!(windows) {
                "LOCALAPPDATA"
            } else {
                "HOME"
            })
            .context("Set SOLVENTIQ_HOME")?,
        )
        .join("SolventIQ-Workbench")
    };
    ensure!(dir.is_absolute(), "Use an absolute library path");
    if !dir.exists() {
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&dir)?;
    }
    ensure!(
        !dir.is_symlink() && dir.is_dir(),
        "Choose a private folder, without links"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            dir.metadata()?.permissions().mode() & 0o077 == 0,
            "Choose a private mode 0700 directory"
        );
    }
    Ok(dir)
}
fn read(path: &Path, cap: usize) -> Result<Vec<u8>> {
    ensure!(
        path.symlink_metadata()?.is_file(),
        "Choose a regular file without links"
    );
    let f = fs::File::open(path)?;
    ensure!(
        f.metadata()?.len() <= cap as u64,
        "Input exceeds size limit"
    );
    let mut b = vec![];
    f.take(cap as u64 + 1).read_to_end(&mut b)?;
    ensure!(b.len() <= cap, "Growing input");
    Ok(b)
}
pub fn import(path: &Path) -> Result<Arc<FileData>> {
    let name = path
        .file_name()
        .context("Missing filename")?
        .to_string_lossy()
        .into_owned();
    Ok(Arc::new(FileData::new(name, &read(path, LIMIT)?)?))
}
/// Same-directory, exclusive publication. Remnants are never considered snapshots.
pub fn publish(dst: &Path, b: &[u8]) -> Result<()> {
    ensure!(b.len() <= CAP, "Export exceeds 96 MiB");
    let dir = dst
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    ensure!(
        !dir.is_symlink() && dir.is_dir(),
        "Choose an existing destination without links"
    );
    let part = dir.join(format!(".{}-{}.part", std::process::id(), stamp()));
    let mut o = fs::OpenOptions::new();
    o.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o.open(&part)?;
    let result = (|| -> Result<()> {
        f.write_all(b)?;
        f.sync_all()?;
        drop(f);
        fs::hard_link(&part, dst)
            .context("Destination exists or cannot create an exclusive file")?;
        Ok(())
    })();
    fs::remove_file(&part)?;
    #[cfg(unix)]
    fs::File::open(dir)?.sync_all()?;
    result
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    schema: String,
    utc: String,
    project: Project,
    analysis: Option<Arc<Analysis>>,
}
pub fn encode(p: &Project, a: Option<Arc<Analysis>>, utc: String) -> Result<Vec<u8>> {
    p.structural()?;
    let mut bytes = serde_json::to_vec(&Snapshot {
        schema: VERSION.into(),
        utc,
        project: p.clone(),
        analysis: a,
    })?;
    ensure!(bytes.len() + 65 <= CAP, "Snapshot too large");
    bytes.push(b'\n');
    let digest = hash(&bytes);
    bytes.extend(digest.as_bytes());
    Ok(bytes)
}
pub fn open(path: &Path) -> Result<Project> {
    let bytes = read(path, CAP)?;
    ensure!(bytes.len() > 65, "Incomplete project");
    let (b, s) = bytes.split_at(bytes.len() - 64);
    ensure!(
        hash(b).as_bytes() == s,
        "Project checksum failed. Restore a previous revision"
    );
    let mut snap: Snapshot =
        serde_json::from_slice(b).context("Unsupported or corrupt snapshot")?;
    ensure!(
        snap.schema == VERSION,
        "Unsupported version. Use matching Workbench"
    );
    snap.project.structural()?;
    for source in &snap.project.sources {
        source.file.bytes()?;
    }
    snap.project.parent = Some(hash(b));
    // Stored numerical results are history, never trusted for a new calculation.
    Ok(snap.project)
}
pub fn revisions(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut list: Vec<_> = fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|s| s == "siq") && !p.is_symlink())
        .collect();
    list.sort_unstable_by(|a, b| b.cmp(a));
    Ok(list)
}
pub fn save(dir: &Path, p: &Project, a: Option<Arc<Analysis>>, kind: &str) -> Result<PathBuf> {
    ensure!(
        ["save", "archive", "backup", "copy", "review", "before"].contains(&kind),
        "Invalid snapshot type"
    );
    let key = stamp();
    let title: String = p
        .name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ' ')
        .take(40)
        .collect();
    let path = dir.join(format!("{key} {kind} {title}.siq"));
    publish(&path, &encode(p, a, key)?)?;
    Ok(path)
}
