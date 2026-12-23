/*!
    Constants for working with Luau module paths.
*/

pub const FILE_CHUNK_PREFIX: char = '@';
/// Chunk name of the main script in a standalone binary, which has no file on disk.
pub const STANDALONE_CHUNK_NAME: &str = "STANDALONE";
pub const FILE_NAME_INIT: &str = "init";
pub const FILE_NAME_CONFIG: &str = ".luaurc";
pub const FILE_EXTENSIONS: [&str; 2] = ["luau", "lua"];
