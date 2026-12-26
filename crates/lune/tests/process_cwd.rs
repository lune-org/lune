#![cfg(all(feature = "std-process", feature = "std-fs"))]
#![allow(clippy::cargo_common_metadata)]

use std::{env, fs};

use lune::Runtime;
use lune_utils::path::clean_path_and_make_absolute;

const SCRIPT: &str = r#"
    local process = require("@lune/process")
    local fs = require("@lune/fs")
    local marker = fs.readDir(".")[1]
    assert(type(process.cwd) == "string")
    assert(fs.isFile(process.cwd .. marker), process.cwd .. marker)
"#;

// Keep this test in its own integration test binary: the cwd is process-wide.
#[test]
fn process_cwd_follows_directory_changes_between_runtimes() -> anyhow::Result<()> {
    let original = env::current_dir()?;
    let root = tempfile::tempdir()?;

    for name in ["a", "b"] {
        let dir = root.path().join(name);
        let marker = format!("in-{name}");
        fs::create_dir(&dir)?;
        fs::write(dir.join(&marker), "")?;

        env::set_current_dir(&dir)?;
        let result =
            async_io::block_on(async { Runtime::new()?.run_custom("script", SCRIPT).await });
        let resolved = clean_path_and_make_absolute(&marker);
        env::set_current_dir(&original)?;

        assert!(result?.success());
        assert!(resolved.is_file(), "{}", resolved.display());
    }

    Ok(())
}
