local roblox = require("@lune/roblox")
local Instance = roblox.Instance

local game = Instance.new("DataModel")

-- Workspace should always exist as a "Workspace" property, or be created when accessed

local workspace = (game :: any).Workspace
assert(workspace ~= nil)
assert(workspace:IsA("Workspace"))
assert(workspace == game:FindFirstChildOfClass("Workspace"))

-- GetService and FindService should work, GetService should create services that don't exist

assert(game:FindService("CSGDictionaryService") == nil)
assert(game:GetService("CSGDictionaryService"))
assert(game:FindService("CSGDictionaryService") ~= nil)

-- Service names should be strict and not allow weird characters or substrings

assert(not pcall(function()
	game:GetService("wrorokspacey")
end))

assert(not pcall(function()
	game:GetService("Work-space")
end))

assert(not pcall(function()
	game:GetService("workspac")
end))

-- Non-DataModel instances should not get a Workspace, but should still find a child named Workspace

local folder: any = Instance.new("Folder")
assert(not pcall(function()
	return folder.Workspace
end))

local child = Instance.new("Model")
child.Name = "Workspace"
child.Parent = folder
assert(folder.Workspace == child)
