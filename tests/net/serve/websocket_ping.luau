local net = require("@lune/net")
local task = require("@lune/task")

local PORT = 8877
local MESSAGE = "Hello after ping!"

local received: string? = nil

local handle = net.serve(PORT, {
	handleWebSocket = function(socket)
		received = socket:next()
		socket:close()
	end,
})

local stream = net.tcp.connect("127.0.0.1", PORT)

stream:write(
	"GET / HTTP/1.1\r\n"
		.. `Host: 127.0.0.1:{PORT}\r\n`
		.. "Connection: Upgrade\r\n"
		.. "Upgrade: websocket\r\n"
		.. "Sec-WebSocket-Version: 13\r\n"
		.. "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
)

local handshake = stream:read()
assert(
	handshake ~= nil and string.find(handshake, "101", 1, true) ~= nil,
	"Server should accept the web socket upgrade"
)

local MASK = "\0\0\0\0"
local PING = "\x89\x80" .. MASK
local PONG = "\x8A\x80" .. MASK
local TEXT = "\x81" .. string.char(0x80 + #MESSAGE) .. MASK .. MESSAGE

stream:write(PING .. PONG .. TEXT)

local deadline = os.clock() + 2
while received == nil and os.clock() < deadline do
	task.wait()
end

assert(received == MESSAGE, "Ping and pong frames should be skipped by socket:next()")

stream:close()
handle:stop()
