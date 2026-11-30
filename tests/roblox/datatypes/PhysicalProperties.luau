local roblox = require("@lune/roblox") :: any
local PhysicalProperties = roblox.PhysicalProperties
local Enum = roblox.Enum

-- Constructors & properties

PhysicalProperties.new(Enum.Material.SmoothPlastic)
PhysicalProperties.new(0, 0, 0)
PhysicalProperties.new(0, 0, 0, 0, 0)

assert(not pcall(function()
	return PhysicalProperties.new()
end))
assert(not pcall(function()
	return PhysicalProperties.new(false)
end))
assert(not pcall(function()
	return PhysicalProperties.new({})
end))
assert(not pcall(function()
	return PhysicalProperties.new(newproxy(true))
end))
assert(not pcall(function()
	return PhysicalProperties.new(Enum.Axis.X)
end))

assert(PhysicalProperties.new(1, 2, 3).FrictionWeight == 1)
assert(PhysicalProperties.new(1, 2, 3).ElasticityWeight == 1)
assert(PhysicalProperties.new(1, 2, 3).AcousticAbsorption == 1)

assert(PhysicalProperties.new(1.5, 0.25, 0.75, 4, 5, 0.5).Density == 1.5)
assert(PhysicalProperties.new(1.5, 0.25, 0.75, 4, 5, 0.5).Friction == 0.25)
assert(PhysicalProperties.new(1.5, 0.25, 0.75, 4, 5, 0.5).Elasticity == 0.75)
assert(PhysicalProperties.new(1.5, 0.25, 0.75, 4, 5, 0.5).FrictionWeight == 4)
assert(PhysicalProperties.new(1.5, 0.25, 0.75, 4, 5, 0.5).ElasticityWeight == 5)
assert(PhysicalProperties.new(1.5, 0.25, 0.75, 4, 5, 0.5).AcousticAbsorption == 0.5)

local function fuzzyEq(n0: number, n1: number)
	return math.abs(n1 - n0) <= 0.0001
end

local plastic = PhysicalProperties.new(Enum.Material.Plastic)
assert(fuzzyEq(plastic.Density, 0.7))
assert(fuzzyEq(plastic.Friction, 0.3))
assert(fuzzyEq(plastic.Elasticity, 0.5))

local splastic = PhysicalProperties.new(Enum.Material.SmoothPlastic)
assert(fuzzyEq(splastic.Density, 0.7))
assert(fuzzyEq(splastic.Friction, 0.2))
assert(fuzzyEq(splastic.Elasticity, 0.5))

local sand = PhysicalProperties.new(Enum.Material.Sand)
assert(fuzzyEq(sand.Density, 1.6))
assert(fuzzyEq(sand.Friction, 0.5))
assert(fuzzyEq(sand.Elasticity, 0.05))
assert(fuzzyEq(sand.FrictionWeight, 5))
assert(fuzzyEq(sand.ElasticityWeight, 2.5))
assert(fuzzyEq(sand.AcousticAbsorption, 0.55))

-- Components are clamped to the ranges that Roblox allows

local low = PhysicalProperties.new(-1, -1, -1, -1, -1, -1)
assert(math.abs(low.Density - 0.0001) < 1e-9)
assert(low.Friction == 0)
assert(low.Elasticity == 0)
assert(low.FrictionWeight == 0)
assert(low.ElasticityWeight == 0)
assert(low.AcousticAbsorption == 0)

local high = PhysicalProperties.new(1000, 1000, 1000, 1000, 1000, 1000)
assert(high.Density == 100)
assert(high.Friction == 2)
assert(high.Elasticity == 1)
assert(high.FrictionWeight == 100)
assert(high.ElasticityWeight == 100)
assert(high.AcousticAbsorption == 1)

-- Ops

assert(not pcall(function()
	return PhysicalProperties.new() + PhysicalProperties.new()
end))
assert(not pcall(function()
	return PhysicalProperties.new() / PhysicalProperties.new()
end))
