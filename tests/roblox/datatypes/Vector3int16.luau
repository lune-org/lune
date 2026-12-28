local roblox = require("@lune/roblox") :: any
local Vector3int16 = roblox.Vector3int16

-- Constructors & properties

Vector3int16.new()
Vector3int16.new(0)
Vector3int16.new(0, 0)
Vector3int16.new(0, 0, 0)

-- Fractional numbers truncate, as in Roblox
assert(Vector3int16.new(1.9, -2.1, 3.5).X == 1)
assert(Vector3int16.new(1.9, -2.1, 3.5).Y == -2)
assert(Vector3int16.new(1.9, -2.1, 3.5).Z == 3)

assert(not pcall(function()
	return Vector3int16.new(999_999, 999_999, 999_999)
end))
assert(not pcall(function()
	return Vector3int16.new(false)
end))
assert(not pcall(function()
	return Vector3int16.new("", "")
end))
assert(not pcall(function()
	return Vector3int16.new(newproxy(true))
end))

assert(Vector3int16.new(1, 2, 3).X == 1)
assert(Vector3int16.new(1, 2, 3).Y == 2)
assert(Vector3int16.new(1, 2, 3).Z == 3)

-- Ops

assert(Vector3int16.new(2, 4, 8) + Vector3int16.new(1, 1, 1) == Vector3int16.new(3, 5, 9))
assert(Vector3int16.new(2, 4, 8) - Vector3int16.new(1, 1, 1) == Vector3int16.new(1, 3, 7))
assert(Vector3int16.new(2, 4, 8) * Vector3int16.new(1, 1, 2) == Vector3int16.new(2, 4, 16))
assert(Vector3int16.new(2, 4, 8) / Vector3int16.new(1, 1, 2) == Vector3int16.new(2, 4, 4))

assert(Vector3int16.new(2, 4, 8) * 2 == Vector3int16.new(4, 8, 16))
assert(2 * Vector3int16.new(2, 4, 8) == Vector3int16.new(4, 8, 16)) -- scalar on the left
assert(Vector3int16.new(2, 4, 8) / 2 == Vector3int16.new(1, 2, 4))
assert(8 / Vector3int16.new(1, 2, 4) == Vector3int16.new(8, 4, 2)) -- scalar on the left
assert(7 / Vector3int16.new(2, 3, -2) == Vector3int16.new(3, 2, -3))
assert(not pcall(function()
	return 8 / Vector3int16.new(0, 2, 4)
end))

-- Ops wrap around the 16-bit range, as in Roblox

assert(Vector3int16.new(32767, 0, 0) + Vector3int16.new(1, 0, 0) == Vector3int16.new(-32768, 0, 0))
assert(Vector3int16.new(-32768, 0, 0) - Vector3int16.new(1, 0, 0) == Vector3int16.new(32767, 0, 0))
assert(-Vector3int16.new(-32768, 0, 0) == Vector3int16.new(-32768, 0, 0))
assert(Vector3int16.new(256, 0, 0) * Vector3int16.new(256, 0, 0) == Vector3int16.new(0, 0, 0))
assert(Vector3int16.new(100, 0, 0) * 1000 == Vector3int16.new(-31072, 0, 0))
assert(Vector3int16.new(30000, 0, 0) * 30000 * 30000 == Vector3int16.new(-20480, 0, 0))
assert(Vector3int16.new(-32768, 0, 0) / -1 == Vector3int16.new(-32768, 0, 0))

-- Dividing by zero is an error, as in Roblox

local function assertDivideByZero(f: () -> any)
	local success, message = pcall(f)
	assert(not success)
	assert(string.find(tostring(message), "by zero", 1, true))
end

assertDivideByZero(function()
	return Vector3int16.new(1, 2, 3) / 0
end)
assertDivideByZero(function()
	return Vector3int16.new(1, 2, 3) / Vector3int16.new(1, 0, 1)
end)
