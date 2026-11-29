local function sayac_yap(baslangic)
    local n = baslangic
    return function(ek)
        n += ek
        return n
    end
end

local s = sayac_yap(10)
print("Sonuc:", s(5), s(15))
