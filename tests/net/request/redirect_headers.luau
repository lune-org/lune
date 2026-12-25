local net = require("@lune/net")

local PORT_A = 8878
local PORT_B = 8879
local URL_A = `http://127.0.0.1:{PORT_A}`
local URL_B = `http://127.0.0.1:{PORT_B}`

local HEADERS = {
	["Authorization"] = "Bearer secret",
	["Cookie"] = "session=secret",
	["Proxy-Authorization"] = "Basic secret",
	["X-Custom"] = "kept",
}

local seen: { [string]: string } = {}

local function landing(request: net.ServeRequest): string
	seen = request.headers
	return "ok"
end

local handleA = net.serve(PORT_A, function(request)
	if request.path == "/landing" then
		return landing(request)
	end
	local target = if request.path == "/cross" then URL_B else URL_A
	return {
		status = 302,
		headers = { Location = `{target}/landing` },
		body = "",
	}
end)

local handleB = net.serve(PORT_B, landing)

local same = net.request({ url = `{URL_A}/same`, headers = HEADERS })
assert(same.ok, "Same-origin redirect should succeed")
assert(seen["authorization"] == HEADERS["Authorization"], "Same-origin redirect should keep auth")
assert(seen["cookie"] == HEADERS["Cookie"], "Same-origin redirect should keep cookies")

local cross = net.request({ url = `{URL_A}/cross`, headers = HEADERS })
assert(cross.ok, "Cross-origin redirect should succeed")
assert(seen["authorization"] == nil, "Cross-origin redirect should strip authorization")
assert(seen["cookie"] == nil, "Cross-origin redirect should strip cookies")
assert(seen["proxy-authorization"] == nil, "Cross-origin redirect should strip proxy auth")
assert(seen["x-custom"] == HEADERS["X-Custom"], "Cross-origin redirect should keep other headers")

handleA:stop()
handleB:stop()
