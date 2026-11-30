local roblox = require("@lune/roblox") :: any
local NumberSequence = roblox.NumberSequence
local NumberSequenceKeypoint = roblox.NumberSequenceKeypoint

-- Constructors & properties

NumberSequence.new(0)
NumberSequence.new(0, 0)

-- Two-value form must build a ramp, not drop the second argument
local ramp = NumberSequence.new(0, 1)
assert(#ramp.Keypoints == 2)
assert(ramp.Keypoints[1] == NumberSequenceKeypoint.new(0, 0))
assert(ramp.Keypoints[2] == NumberSequenceKeypoint.new(1, 1))

-- Single-value form builds a constant sequence
local constant = NumberSequence.new(0.25)
assert(#constant.Keypoints == 2)
assert(constant.Keypoints[1] == NumberSequenceKeypoint.new(0, 0.25))
assert(constant.Keypoints[2] == NumberSequenceKeypoint.new(1, 0.25))

local sequence = NumberSequence.new({
	NumberSequenceKeypoint.new(0, 1),
	NumberSequenceKeypoint.new(0.5, 0.5),
	NumberSequenceKeypoint.new(1, 0),
})

assert(not pcall(function()
	return NumberSequence.new()
end))
assert(not pcall(function()
	return NumberSequence.new(false)
end))
assert(not pcall(function()
	return NumberSequence.new("", "")
end))
assert(not pcall(function()
	return NumberSequence.new(newproxy(true))
end))

assert(#sequence.Keypoints == 3)
assert(sequence.Keypoints[1] == NumberSequenceKeypoint.new(0, 1))
assert(sequence.Keypoints[2] == NumberSequenceKeypoint.new(0.5, 0.5))
assert(sequence.Keypoints[3] == NumberSequenceKeypoint.new(1, 0))

-- Keypoints must be valid, the same as in Roblox

local function keypointsAt(times: { number })
	local keypoints = {}
	for _, time in times do
		table.insert(keypoints, NumberSequenceKeypoint.new(time, 1))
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
	local success, result = pcall(NumberSequence.new, keypoints)
	assert(not success)
	assert(string.find(tostring(result), message, 1, true))
end

assertInvalid(keypointsAt({ 0 }), "requires at least 2 keypoints")
assertInvalid(keypointsAt({ 0, 0.7, 0.3, 1 }), "must be ordered by time")
assertInvalid(keypointsAt({ 0.2, 1 }), "must start at time=0.0")
assertInvalid(keypointsAt({ 0, 0.8 }), "must end at time=1.0")
assertInvalid(evenlySpaced(21), "table is too long")

assert(#NumberSequence.new(evenlySpaced(20)).Keypoints == 20)
assert(#NumberSequence.new(keypointsAt({ 0, 0.5, 0.5, 1 })).Keypoints == 4)
assert(#NumberSequence.new(keypointsAt({ 0.00005, 0.99995 })).Keypoints == 2)
