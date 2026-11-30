local fs = require("@lune/fs")
local net = require("@lune/net")
local serde = require("@lune/serde")

local URL =
	"https://gist.githubusercontent.com/Anaminus/49ac255a68e7a7bc3cdd72b602d5071f/raw/f1534dcae312dbfda716b7677f8ac338b565afc3/BrickColor.json"

local FILE = "crates/lune-roblox/src/datatypes/types/brick_color.rs"
local MARKER = "const BRICK_COLOR_DEFAULT: u16"

local json = serde.decode("json", net.request(URL).body)

-- NOTE: Sorting by number means that lookups by name or by nearest
-- color pick the lowest number, whenever more than one color matches
table.sort(json.BrickColors, function(a, b)
	return a.Number < b.Number
end)

local function formatColor(color)
	return string.format(
		'(%d, "%s", (%d, %d, %d))',
		color.Number,
		color.Name,
		color.Color8[1],
		color.Color8[2],
		color.Color8[3]
	)
end

local defaultColor
for _, color in json.BrickColors do
	if color.Number == json.Default then
		defaultColor = color
		break
	end
end
assert(defaultColor ~= nil, "Missing default brick color")

local contents = ""

contents ..= "const BRICK_COLOR_DEFAULT: u16 = "
contents ..= tostring(json.Default)
contents ..= ";\n"

contents ..= "\nconst BRICK_COLOR_DEFAULT_VALUE: &(u16, &str, (u8, u8, u8)) = &"
contents ..= formatColor(defaultColor)
contents ..= ";\n"

contents ..= "\nconst BRICK_COLOR_VALUES: &[(u16, &str, (u8, u8, u8))] = &[\n"
for _, color in json.BrickColors do
	contents ..= string.format("    %s,\n", formatColor(color))
end
contents ..= "];\n"

contents ..= "\nconst BRICK_COLOR_PALETTE: &[u16] = &["
contents ..= table.concat(json.Palette, ", ")
contents ..= "];\n"

contents ..= "\nconst BRICK_COLOR_CONSTRUCTORS: &[(&str, u16)] = &["
for key, number in json.Constructors do
	contents ..= string.format('    ("%s", %d),\n', key, number)
end
contents ..= "];\n"

-- The generated code makes up the end of the brick color source file,
-- so everything before it is kept, and everything after it is replaced
local source = fs.readFile(FILE)
local start = string.find(source, MARKER, 1, true)
assert(start ~= nil, "Missing generated code in " .. FILE)

fs.writeFile(FILE, string.sub(source, 1, start - 1) .. contents)
