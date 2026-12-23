local roblox = require("@lune/roblox")
local Instance = roblox.Instance

-- CurrentCamera on a ViewportFrame is its own property, and must
-- not be handled like the one on Workspace

local frame: any = Instance.new("ViewportFrame")
assert(frame.CurrentCamera == nil)

local camera = Instance.new("Camera")
camera.Parent = frame
frame.CurrentCamera = camera
assert(frame.CurrentCamera == camera)

-- Reading it should not create a camera, like Workspace does

local otherFrame: any = Instance.new("ViewportFrame")
assert(otherFrame.CurrentCamera == nil)
assert(otherFrame:FindFirstChildOfClass("Camera") == nil)
