#!/usr/bin/env lua
-- A sample that tries the corners of Lua.
--[[ A long
comment ]]
--[==[ another ]] one ]==]
local M = {}
local str = "tab\t\"quoted\" \x41 \u{e9}"
local single = 'it\'s'
local long = [[a long
string]]
local level = [==[with ]] inside]==]
local n = 0x1F + 1.5e3 + 0xA.8p1 - 3 // 2 % 4 ^ 2

function M.greet(name, ...)
  local args = { ... }
  print(string.format("Hello, %s!", name or "world"), #args)
  for i, v in ipairs(args) do
    if v ~= nil and not (v == false) then goto continue end
    ::continue::
  end
  while true do break end
  repeat n = n - 1 until n <= 0
  return table.concat(args, ", "), io.write, mymodule.func
end

local mt = setmetatable({}, { __index = function(t, k) return k .. "!" end })
local a <const>, b <close> = 1, nil
return M
