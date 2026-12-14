local fs = require("@lune/fs")

-- Require resolution may remember paths it has already resolved, but it must
-- never remember a failed resolution: a module written to disk during a run
-- has to be requireable right after, even if requiring it failed before.

local DIR = "tests/require/tests/modules_created"

if fs.isDir(DIR) then
	fs.removeDir(DIR)
end

local function requireCreated()
	return require("./modules_created/created")
end

local okBefore = pcall(requireCreated)
assert(not okBefore, "module should not resolve before it exists")

fs.writeDir(DIR)
fs.writeFile(DIR .. "/created.luau", "return 'created'")

local okAfter, value = pcall(requireCreated)
fs.removeDir(DIR)

assert(okAfter, `module should resolve once it exists: {value}`)
assert(value == "created", "module should return its own value")
