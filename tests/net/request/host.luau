local net = require("@lune/net")

local PORT = 8871
local AUTHORITY = `127.0.0.1:{PORT}`

local handle = net.serve(PORT, function(request)
	if request.path == "/redirect-absolute" then
		return { status = 302, headers = { location = `http://{AUTHORITY}/host` } }
	elseif request.path == "/redirect-relative" then
		return { status = 302, headers = { location = "/host" } }
	end
	return request.headers.host or "<none>"
end)

local function expect(path: string, host: string?, expected: string)
	local response = net.request({
		url = `http://{AUTHORITY}{path}`,
		headers = if host then { host = host } else {},
	})
	assert(response.body == expected, `{path}: expected Host "{expected}", got "{response.body}"`)
end

-- A non-default port must be part of the Host header
expect("/host", nil, AUTHORITY)

-- A Host header given by the script must not be overwritten
expect("/host", "example.com", "example.com")

-- Redirects must send the Host of the URL being requested
expect("/redirect-absolute", nil, AUTHORITY)
expect("/redirect-absolute", "example.com", AUTHORITY)
expect("/redirect-relative", nil, AUTHORITY)

handle:stop()
