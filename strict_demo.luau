--!strict
type Callback = (...any) -> ...any
type State = { Name: string, OnEnter: ((owner: any) -> ())?, Transitions: { [string]: (owner: any) -> boolean } }

local EventBus = {}
EventBus.__index = EventBus

function EventBus.new()
    return setmetatable({ _listeners = {} :: { [string]: { Callback } } }, EventBus)
end

function EventBus:On(event: string, callback: Callback): () -> ()
    local list = self._listeners[event]
    if not list then
        list = {}
        self._listeners[event] = list
    end
    table.insert(list, callback)
    return function()
        for i = #list, 1, -1 do
            if list[i] == callback then table.remove(list, i) break end
        end
    end
end

function EventBus:Emit(event: string, ...: any)
    local list = self._listeners[event]
    if not list then return end
    for _, cb in list do
        cb(...)
    end
end

local bus = EventBus.new()
bus:On("ping", function(a, b)
    print("EventBus OK:", a, b)
end)
bus:Emit("ping", 10, 20)
