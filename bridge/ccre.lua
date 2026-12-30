-- CCRE link for darktable 5.8.0 / Lua 9.8.0 on Windows x64.
-- SPDX-License-Identifier: GPL-3.0-or-later
-- This session is started through --luacmd. No installation or luarc changes.
local dt=require "darktable"
local root=os.getenv("CCRE_WIRE")
local dll=os.getenv("CCRE_DLL")
if not root or not dll then return end
local eventName="ccre."..root:match("([^/]+)$")
local function readfile(name,limit)
    local f=io.open(root.."/"..name,"rb")
    if not f then return nil end
    local s=f:read(limit)
    f:close()
    return s
end
local function publish(name,text)
    local file=root.."/"..name
    local f=assert(io.open(file..".next","wb"))
    assert(f:write(text))
    assert(f:close())
    os.remove(file)
    assert(os.rename(file..".next",file))
end
local serial=0
local function state(status,text)
    serial=serial+1
    publish("state",serial.."\n"..status.."\n"..(text or ""))
end
local active,changed=true,true
local dirtyAt,cycles=0,0
local prior,history,order,mode=nil,nil,nil,nil
local seen=0
local function dirty()
    if not active then return end
    changed=true
    dirtyAt=cycles
end
-- Take the new image only from a completed load or pixelpipe event. The
-- display_image getter in this host writes the history and can race teardown.
local imageNow=nil
local watches={"darkroom-image-loaded","view-changed","darkroom-image-history-changed","pixelpipe-processing-complete"}
local function receive(event,a,b)
    if not active then return end
    if event=="view-changed" then
        if not b or b.id~="darkroom" then imageNow=nil end
    elseif event=="darkroom-image-loaded" then
        if a then imageNow=b else imageNow=nil end
    elseif event=="pixelpipe-processing-complete" and a then imageNow=a end
    dirty()
end
local function current() return imageNow end

-- Keep all non-editing XMP data. Replace the two arrays with the active
-- history, respecting undo. The text only goes to the private session.
local function splice(xml,key,body)
    local tag="darktable:"..key
    local block="<"..tag.."><rdf:Seq>"..body.."</rdf:Seq></"..tag..">"
    local value,n=xml:gsub("<"..tag..">.-</"..tag..">",function() return block end)
    if n~=1 then return nil end
    return value
end
local function compose(xml,rows,sequence)
    local n,version,masks,items=rows:match("^(%d+)\n(%d+)\n([^\n]*)\n(.+)$")
    if not n or not items or not sequence:match("^rawprepare,0,[%w_,]+,gamma,0$") then return nil end
    xml=xml:gsub('%s+darktable:history_[a-z]+_hash="[^"]*"',"")
    xml=xml:gsub('%s+darktable:iop_order_list="[^"]*"',"")
    local count
    xml,count=xml:gsub('darktable:history_end="%d+"','darktable:history_end="'..n..'"')
    if count~=1 then return nil end
    xml,count=xml:gsub('darktable:iop_order_version="%d+"','darktable:iop_order_version="'..version..'" darktable:iop_order_list="'..sequence..'"')
    if count~=1 then return nil end
    xml=splice(xml,"masks_history",masks)
    if xml then xml=splice(xml,"history",items) end
    return xml
end
local function enter(status,detail)
    if mode~=status or prior then
        mode=status
        prior,history,order=nil,nil,nil
        state(status,detail)
    end
end
local function run()
    if dt.configuration.version~="5.8.0" or dt.configuration.api_version_string~="9.8.0" then
        error("仅支持 darktable 5.8.0 / Lua API 9.8.0")
    end
    local fetch=assert(package.loadlib(dll,"ccre_snapshot"))
    local activeRows=assert(package.loadlib(dll,"ccre_live"))
    local function snapshot(id)
        local status,rows,pipe=activeRows(id)
        if status~="ok" then return nil,nil,status end
        local base=fetch(id)
        if not base then return nil,nil,"XMP" end
        return compose(base,rows,pipe),pipe
    end
    for _,key in ipairs(watches) do dt.register_event(eventName,key,receive) end
    local pending=0
    enter("waiting")
    -- An in-flight request expires if the user changes either image or history.
    local function refresh(force)
        local image=current()
        if not image then enter("waiting");return end
        local key=tostring(image.id)
        local xml,pipe,why=snapshot(image.id)
        if not xml or not pipe then
            if why=="inactive" then enter("waiting");pending=0;return end
            if why=="pending" and pending<26 then
                pending=pending+1
                if pending>2 or prior~=key then enter("waiting") end
                dirty();return
            end
            pending=0
            enter("error","无法安全读取当前编辑 · "..tostring(why or "XMP 结构").."。请结束编辑后刷新联动。")
            return
        end
        pending=0
        if #xml>16*1024*1024 then enter("error","此照片的编辑与蒙版记录超过 16 MiB");return end
        local after=current()
        if not after or after.id~=image.id then changed=true;return end
        if force or prior~=key or history~=xml or order~=pipe then
            prior,history,order=key,xml,pipe
            mode="active"
            local name=image.path:gsub("\\","/").."/"..image.filename
            publish("snapshot",(serial+1).."\n"..key.."\n"..name.."\n"..order.."\n"..history)
            state("active",key)
        end
    end
    local function issue(req)
        local number,revision,id=req:match("^(%d+)\n(%d+)\n(%d+)$")
        if not number or tonumber(number)<=seen then return end
        seen=tonumber(number)
        local function finish(message) publish("result",number.."\n"..message) end
        local image=current()
        if not image or tostring(serial)~=revision or tostring(image.id)~=id or id~=prior then
            finish("error\n照片或编辑已变化，请重新查看后确认")
            return
        end
        local live,pipe=snapshot(image.id)
        if not live or live~=history or pipe~=order then
            finish("error\n暗房编辑已变化，已取消应用")
            dirty()
            return
        end
        local target=root.."/recipe-"..number..".xmp"
        local f=io.open(target,"rb")
        if not f then finish("error\n确认文件不存在");return end
        f:close()
        local again=current()
        if not again or again.id~=image.id then finish("error\n暗房已切换照片");return end
        -- The sole edit path. Never apply to the user's existing version.
        local ok,copy=pcall(function() return image:duplicate_with_history() end)
        if not ok or not copy or copy.id==image.id then
            finish("error\n未能确认新版本，请先检查 darktable 的版本列表")
            return
        end
        local saved,applied=pcall(function() return copy:apply_sidecar(target) end)
        if not saved or not applied then
            finish("error\n已生成版本 "..tostring(copy.duplicate_index).."，但配方写入失败，请在暗房检查")
            return
        end
        local x,modules=fetch(copy.id)
        if not x or not modules or #x>16*1024*1024 then
            finish("error\n已创建版本，回读配方失败，请检查后再操作")
            return
        end
        if not pcall(publish,"saved-"..number,modules.."\n"..x) then
            finish("error\n已创建版本，无法送回配方，请检查新版本")
            return
        end
        finish("ok\n"..tostring(copy.duplicate_index).."\n"..tostring(copy.id))
        dt.print("CCRE · 已创建版本 "..tostring(copy.duplicate_index))
        dirty()
    end
    local check=0
    local lease=nil
    local expires=os.time()+120
    while active do
        dt.control.sleep(100)
        cycles=cycles+1
        if readfile("stop",8) or not readfile("session",8) then break end
        if cycles%30==1 then
            local value=readfile("lease",64)
            if value and value~=lease then lease=value;expires=os.time()+120 end
            if os.time()>expires then break end
        end
        if cycles%4==0 then
            local manual=tonumber(readfile("sync",40))
            if manual and manual~=check then check=manual;changed=false;refresh(true) end
        end
        if changed and cycles>dirtyAt then
            changed=false
            refresh(false)
        end
        local req=readfile("request",120)
        if req then os.remove(root.."/request");issue(req) end
    end
end
dt.control.dispatch(function()
    local ok,err=pcall(run)
    active=false
    for _,key in ipairs(watches) do
        pcall(dt.destroy_event,eventName,key)
    end
    if not ok then
        pcall(state,"failed",tostring(err):sub(1,500))
    else
        pcall(state,"ended","联动已断开")
    end
end)
