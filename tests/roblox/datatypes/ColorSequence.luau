local roblox = require("@lune/roblox") :: any
local Color3 = roblox.Color3
local ColorSequence = roblox.ColorSequence
local ColorSequenceKeypoint = roblox.ColorSequenceKeypoint

-- Constructors & properties

ColorSequence.new(Color3.new())
ColorSequence.new(Color3.new(), Color3.new())
local sequence = ColorSequence.new({
	ColorSequenceKeypoint.new(0, Color3.new(1, 0, 0)),
	ColorSequenceKeypoint.new(0.5, Color3.new(0, 1, 0)),
	ColorSequenceKeypoint.new(1, Color3.new(0, 0, 1)),
})

assert(not pcall(function()
	return ColorSequence.new()
end))
assert(not pcall(function()
	return ColorSequence.new(0.5)
end))
assert(not pcall(function()
	return ColorSequence.new(false)
end))
assert(not pcall(function()
	return ColorSequence.new("", "")
end))
assert(not pcall(function()
	return ColorSequence.new(newproxy(true))
end))

assert(#sequence.Keypoints == 3)
assert(sequence.Keypoints[1] == ColorSequenceKeypoint.new(0, Color3.new(1, 0, 0)))
assert(sequence.Keypoints[2] == ColorSequenceKeypoint.new(0.5, Color3.new(0, 1, 0)))
assert(sequence.Keypoints[3] == ColorSequenceKeypoint.new(1, Color3.new(0, 0, 1)))

-- Keypoints must be valid, the same as in Roblox

local function keypointsAt(times: { number })
	local keypoints = {}
	for _, time in times do
		table.insert(keypoints, ColorSequenceKeypoint.new(time, Color3.new()))
	end
	return keypoints
end

local function evenlySpaced(count: number)
	local times = {}
	for index = 0, count - 1 do
		table.insert(times, index / (count - 1))
	end
	return keypointsAt(times)
end

local function assertInvalid(keypoints, message: string)
	local success, result = pcall(ColorSequence.new, keypoints)
	assert(not success)
	assert(string.find(tostring(result), message, 1, true))
end

assertInvalid(keypointsAt({ 0 }), "requires at least 2 keypoints")
assertInvalid(keypointsAt({ 0, 0.7, 0.3, 1 }), "must be ordered by time")
assertInvalid(keypointsAt({ 0.2, 1 }), "must start at time=0.0")
assertInvalid(keypointsAt({ 0, 0.8 }), "must end at time=1.0")
assertInvalid(evenlySpaced(21), "table is too long")

assert(#ColorSequence.new(evenlySpaced(20)).Keypoints == 20)
assert(#ColorSequence.new(keypointsAt({ 0, 0.5, 0.5, 1 })).Keypoints == 4)
assert(#ColorSequence.new(keypointsAt({ 0.00005, 0.99995 })).Keypoints == 2)
