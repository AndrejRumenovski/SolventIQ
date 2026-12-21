# Local Linux evaluation
Use the local package under target/phase_4/SolventIQ-Workbench-linux-x86_64.tar.gz. It is unsigned, internal only. Ubuntu 26.04 x86-64, glibc, desktop OpenGL with X11 or Wayland libraries and a private writable POSIX filesystem are expected. X11 software rendering tested at 1350 × 875. Minimum logical window 1050 × 720. No Python, Rust or network needed at runtime. See the included SHA256SUMS. Verify in a fresh directory.

```bash
tar -xzf SolventIQ-Workbench-linux-x86_64.tar.gz
cd SolventIQ-Workbench
sha256sum -c SHA256SUMS
./solventiq-workbench
```

1. Start in the simulated paracetamol campaign. Open Experimental data. Inspect G for conflict and A for duplicate. In Solubility analysis hover over A, then check B at 280 K. Open Crystallization on A, confirm 80.81%. Use Reports to export. No action here authorizes a laboratory experiment.
2. Projects lists local revisions. Default is $HOME/SolventIQ-Workbench, created with mode 0700. To isolate trials set SOLVENTIQ_HOME to a new absolute folder under an existing private parent. It must support hard links. The external development disk can inherit broad permissions, so choose a local POSIX home folder.
3. For backup close the app, copy the entire library to authorized independent storage, verify digests and test reopening a copied .siq. For uninstall remove just the application directory after closing. Preserve the library and backups according to the approved retention plan. No installer hooks.

## Platform limits
This environment has the Linux Rust target only, no MinGW linker or native Windows runner. Windows requires a pinned x86_64-pc-windows-msvc build, Windows graphics, path, ACL, NTFS hard-link and file-lock testing, signing and an offline installer review. Test a standard account, reboot, restore and uninstall in a disposable VM before proposing MSIX or MSI. No executable or testing claimed there. macOS signing, notarization and graphics are deferred.
