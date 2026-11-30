local roblox = require("@lune/roblox") :: any
local BrickColor = roblox.BrickColor
local Color3 = roblox.Color3

-- Constructors & properties

BrickColor.new(1)
BrickColor.new("Medium stone grey")

assert(not pcall(function()
	return BrickColor.new(false)
end))
assert(not pcall(function()
	return BrickColor.new({})
end))
assert(not pcall(function()
	return BrickColor.new(newproxy(true))
end))

assert(BrickColor.new("Really red").R == 1)
assert(BrickColor.new("Really red").G == 0)
assert(BrickColor.new("Really red").B == 0)

assert(BrickColor.new("Really red").Number == 1004)
assert(BrickColor.new("Really red").Name == "Really red")
assert(BrickColor.new("Really red").Color == Color3.new(1, 0, 0))

-- Unknown names and numbers give the default, Medium stone grey

assert(BrickColor.new("Not a real color").Number == 194)
assert(BrickColor.new("Not a real color").Name == "Medium stone grey")
assert(BrickColor.new(5000).Number == 194)
assert(BrickColor.new(5000).Name == "Medium stone grey")

-- Ops

assert(not pcall(function()
	return BrickColor.new(1) + BrickColor.new(2)
end))
assert(not pcall(function()
	return BrickColor.new(1) / BrickColor.new(2)
end))
