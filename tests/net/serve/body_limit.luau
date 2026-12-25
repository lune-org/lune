local net = require("@lune/net")
local serde = require("@lune/serde")

local PORT = 8881
local URL = `http://127.0.0.1:{PORT}`
local LIMIT = 4096
local LARGE = string.rep("a", 1024 * 1024)
local LARGE_GZIP = serde.compress("gzip", LARGE)

assert(#LARGE_GZIP < LIMIT, "Compressed test payload should fit within the limit")

local handle = net.serve(PORT, {
	maxBodySize = LIMIT,
	handleRequest = function(request)
		if request.path == "/large" then
			return {
				headers = { ["Content-Encoding"] = "gzip" },
				body = LARGE_GZIP,
			}
		end
		return tostring(#request.body)
	end,
})

local function post(body: string, encoding: string?): net.FetchResponse
	return net.request({
		url = URL,
		method = "POST",
		headers = { ["Content-Encoding"] = encoding } :: { [string]: string },
		body = body,
	})
end

local atLimit = post(string.rep("a", LIMIT))
assert(atLimit.ok and atLimit.body == tostring(LIMIT), "Body at the limit should be accepted")

assert(not post(string.rep("a", LIMIT + 1)).ok, "Body above the limit should be rejected")
assert(not post(LARGE_GZIP, "gzip").ok, "Body decompressing above the limit should be rejected")

local unlimited = net.request(`{URL}/large`)
assert(unlimited.ok and #unlimited.body == #LARGE, "Response within the limit should be accepted")

local raw = net.request({
	url = `{URL}/large`,
	options = { decompress = false, maxBodySize = LIMIT },
})
assert(raw.ok and raw.body == LARGE_GZIP, "Response within the limit should be accepted as-is")

assert(
	not pcall(net.request, { url = `{URL}/large`, options = { maxBodySize = LIMIT } }),
	"Response decompressing above the limit should error"
)
assert(
	not pcall(net.request, { url = `{URL}/large`, options = { maxBodySize = 16 } }),
	"Response above the limit should error"
)

handle:stop()
