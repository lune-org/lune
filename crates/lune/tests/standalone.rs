#![allow(clippy::cargo_common_metadata)]

use std::{env, fs, process::Command};

/**
    A standalone binary should be able to require files, resolving
    them from the directory it is run in.
*/
#[test]
fn standalone_binary_requires_files() {
    let dir = env::temp_dir().join(format!("lune-standalone-{}", std::process::id()));
    fs::create_dir_all(dir.join("folder")).unwrap();

    let files = [
        (
            "main.luau",
            "print(require('./module'))\nprint(require('./folder'))\n",
        ),
        ("module.luau", "return 'module loaded'\n"),
        ("folder/init.luau", "return require('@self/child')\n"),
        ("folder/child.luau", "return require('../sibling')\n"),
        ("sibling.luau", "return 'nested module loaded'\n"),
    ];
    for (path, contents) in files {
        fs::write(dir.join(path), contents).unwrap();
    }

    let build = Command::new(env!("CARGO_BIN_EXE_lune"))
        .args(["build", "main.luau", "--output", "built"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let run = Command::new(dir.join(format!("built{}", env::consts::EXE_SUFFIX)))
        .current_dir(&dir)
        .output()
        .unwrap();

    fs::remove_dir_all(&dir).unwrap();

    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        "module loaded\nnested module loaded\n"
    );
}
