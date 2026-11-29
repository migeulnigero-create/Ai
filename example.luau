-- Örnek Luau Script
local function selamla(isim, tekrar)
    for i = 1, tekrar, 1 do
        print("Merhaba " .. isim .. " #" .. tostring(i))
    end
    return "Tamamlandı!"
end

local sonuc = selamla("Kanka", 3)
print("Durum:", sonuc)
