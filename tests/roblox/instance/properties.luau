local roblox = require("@lune/roblox") :: any
local BrickColor = roblox.BrickColor
local Instance = roblox.Instance
local Vector3 = roblox.Vector3
local CFrame = roblox.CFrame
local Enum = roblox.Enum
local UDim = roblox.UDim

local part = Instance.new("Part")

-- Primitive type properties should work (note that these are inherited from BasePart)

part.Anchored = true
part.CanCollide = true
part.CanQuery = false

assert(part.Anchored == true)
assert(part.CanCollide == true)
assert(part.CanQuery == false)

-- More complex types like Vector3 should work

part.Size = Vector3.one
part.CFrame = CFrame.identity
part.BrickColor = BrickColor.Red()

assert(part.Size == Vector3.one)
assert(part.CFrame == CFrame.identity)
assert(part.BrickColor == BrickColor.Red())

-- Brick colors should keep their number, even when sharing a name with another

for _, number in { 321, 345, 333, 1017 } do
	part.BrickColor = BrickColor.new(number)
	assert(part.BrickColor.Number == number)
end

-- Enums should work (note that these are specific to Part and not on BasePart)

part.Shape = Enum.PartType.Ball

assert(part.Shape == Enum.PartType.Ball)

-- Instance (ref) properties should work with either an instance and nil

local highlight = Instance.new("Highlight")
highlight.Adornee = part
assert(highlight.Adornee == part)
highlight.Adornee = nil
assert(highlight.Adornee == nil)

-- Enums should roundtrip through serde without problem

local decal = Instance.new("Decal")
decal.Face = Enum.NormalId.Top

local decal_ser = roblox.serializeModel({ decal })
local decal_de = roblox.deserializeModel(decal_ser)

assert(decal_de[1].Face == Enum.NormalId.Top)

-- Properties that don't exist for a class should error

local meshPart = Instance.new("MeshPart")

assert(not pcall(function()
	meshPart.Shape = Enum.PartType.Ball
end))

-- We should be able to access properties without first setting them

assert(meshPart.Anchored == false)
assert(meshPart.Material == Enum.Material.Plastic)
assert(meshPart.Size == Vector3.new(4, 1.2, 2))
assert(meshPart.CustomPhysicalProperties == nil)

-- We should be able to get/set SharedStrings

local SANITY_STRING = "Hello, world!"
meshPart.PhysicalConfigData = SANITY_STRING

assert(meshPart.PhysicalConfigData == SANITY_STRING)

-- Instance reference properties should work

local objectValue = Instance.new("ObjectValue")

assert(objectValue.Value == nil)
objectValue.Value = meshPart
assert(objectValue.Value == meshPart)

-- A property that was migrated to something else internally still works

local corner1 = Instance.new("UICorner")
assert(corner1.CornerRadius == UDim.new(0, 8))

local corner2 = Instance.new("UICorner")
corner2.CornerRadius = UDim.new(0, 4)
assert(corner2.CornerRadius == UDim.new(0, 4))
assert(corner2.TopLeftRadius == UDim.new(0, 4))
assert(corner2.BottomRightRadius == UDim.new(0, 4))

local animation1 = Instance.new("Animation")
assert(animation1.AnimationId == "")

local animation2 = Instance.new("Animation")
animation2.AnimationId = "rbxassetid://123"
assert(animation2.AnimationId == "rbxassetid://123")

local gui1 = Instance.new("ScreenGui")
assert(gui1.IgnoreGuiInset == false)

local gui2 = Instance.new("ScreenGui")
gui2.IgnoreGuiInset = true
assert(gui2.IgnoreGuiInset == true)
assert(gui2.ScreenInsets == Enum.ScreenInsets.DeviceSafeInsets)

local mesh1 = Instance.new("CharacterMesh")
assert(mesh1.MeshId == 0)

local mesh2 = Instance.new("CharacterMesh")
mesh2.MeshId = 1234
assert(mesh2.MeshId == 1234)
