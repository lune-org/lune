local roblox = require("@lune/roblox") :: any
local Vector2int16 = roblox.Vector2int16

-- Constructors & properties

Vector2int16.new()
Vector2int16.new(0)
Vector2int16.new(0, 0)

assert(not pcall(function()
	return Vector2int16.new(999_999, 999_999)
end))
assert(not pcall(function()
	return Vector2int16.new(false)
end))
assert(not pcall(function()
	return Vector2int16.new("", "")
end))
assert(not pcall(function()
	return Vector2int16.new(newproxy(true))
end))

assert(Vector2int16.new(1, 2).X == 1)
assert(Vector2int16.new(1, 2).Y == 2)

assert(Vector2int16.new(1.9, -2.1).X == 1)
assert(Vector2int16.new(1.9, -2.1).Y == -2)

-- Ops

assert(Vector2int16.new(2, 4) + Vector2int16.new(1, 1) == Vector2int16.new(3, 5))
assert(Vector2int16.new(2, 4) - Vector2int16.new(1, 1) == Vector2int16.new(1, 3))
assert(Vector2int16.new(2, 4) * Vector2int16.new(1, 2) == Vector2int16.new(2, 8))
assert(Vector2int16.new(2, 4) / Vector2int16.new(1, 2) == Vector2int16.new(2, 2))

assert(Vector2int16.new(2, 4) * 2 == Vector2int16.new(4, 8))
assert(2 * Vector2int16.new(2, 4) == Vector2int16.new(4, 8)) -- scalar on the left
assert(Vector2int16.new(2, 4) / 2 == Vector2int16.new(1, 2))
assert(8 / Vector2int16.new(1, 2) == Vector2int16.new(8, 4)) -- scalar on the left
assert(7.9 / Vector2int16.new(2, 4) == Vector2int16.new(3, 1))
assert(not pcall(function()
	return 8 / Vector2int16.new(0, 2)
end))

-- Ops wrap around the 16-bit range, as in Roblox

assert(Vector2int16.new(32767, 0) + Vector2int16.new(1, 0) == Vector2int16.new(-32768, 0))
assert(Vector2int16.new(-32768, 0) - Vector2int16.new(1, 0) == Vector2int16.new(32767, 0))
assert(-Vector2int16.new(-32768, 0) == Vector2int16.new(-32768, 0))
assert(Vector2int16.new(300, 0) * Vector2int16.new(300, 0) == Vector2int16.new(24464, 0))
assert(Vector2int16.new(100, 0) * 1000 == Vector2int16.new(-31072, 0))
assert(Vector2int16.new(30000, 0) * 30000 * 30000 == Vector2int16.new(-20480, 0))
assert(Vector2int16.new(-32768, 0) / -1 == Vector2int16.new(-32768, 0))

-- Dividing by zero is an error, as in Roblox

local function assertDivideByZero(f: () -> any)
	local success, message = pcall(f)
	assert(not success)
	assert(string.find(tostring(message), "by zero", 1, true))
end

assertDivideByZero(function()
	return Vector2int16.new(1, 2) / 0
end)
assertDivideByZero(function()
	return Vector2int16.new(1, 2) / Vector2int16.new(1, 0)
end)
