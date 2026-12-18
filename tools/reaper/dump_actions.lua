-- Read-only. Lists every Main-section action: id, name, shortcut descriptions.
-- Run: SHORTCUT_MAPPER_DUMP=/abs/path/actions.tsv REAPER -nosplash -nonewinst dump_actions.lua
-- Use a throwaway profile (-cfgfile) if you do not want to touch your real REAPER setup.
local path = assert(os.getenv("SHORTCUT_MAPPER_DUMP"), "set SHORTCUT_MAPPER_DUMP to the output path")
local out = assert(io.open(path .. ".tmp", "w"))
local i = 0
while true do
  local id, name = reaper.kbd_enumerateActions(0, i)
  if not id or id == 0 then break end
  local sc = {}
  for s = 0, reaper.CountActionShortcuts(0, id) - 1 do
    local ok, desc = reaper.GetActionShortcutDesc(0, id, s)
    if ok then sc[#sc + 1] = desc end
  end
  out:write(id, "\t", name, "\t", table.concat(sc, " | "), "\n")
  i = i + 1
end
out:write("# version\t", reaper.GetAppVersion(), "\n")
out:close()
os.rename(path .. ".tmp", path)
