-- Kapsamli Lua/Luau Ozellik Testi (lua5.1 baseline uyumlu)
-- 1. Degiskenler & Aritmetik
local x = 10
x = x + 5
x = x - 3
x = x * 2
x = x / 4
print("T1:", x, 2 ^ 5, 17 % 5, -x, not false)

-- 2. String Birlestirme & Uzunluk
local s = "Luau"
s = s .. " VM"
print("T2:", s, #s)

-- 3. Kosullar & Mantiksal Kisa Devre
local a = (10 > 5) and "evet" or "hayir"
local b = (nil) or "varsayilan"
if x == 6 then
    print("T3:", a, b)
elseif x == 99 then
    print("T3: hata")
else
    print("T3: diger")
end

-- 4. Donguler (for num, while, repeat, break, for-in)
local sum = 0
for i = 1, 10, 2 do
    if i == 7 then break end
    sum = sum + i
end
local w = 0
while w < 3 do
    w = w + 1
end
local r = 0
repeat
    r = r + 1
until r == 2
print("T4:", sum, w, r)

-- 5. Tablolar, Indeksleme, For-In ve Metot Cagrisi
local tbl = { 10, 20, 30, ad = "Kanka" }
tbl["yeni"] = 99
local tsum = 0
for idx, val in ipairs(tbl) do
    tsum = tsum + idx * val
end
local obj = {
    deger = 42,
    getir = function(self, ek)
        return self.deger + ek
    end
}
print("T5:", tbl.ad, tbl["yeni"], tsum, obj:getir(8))

-- 6. Upvalue (Closure) & Coklu Donus Degerleri & Ozyineleme
local function sayac_yap(baslangic)
    local say = baslangic
    return function(artis)
        say = say + artis
        return say
    end
end
local sayac = sayac_yap(100)
print("T6_UV:", sayac(5), sayac(10), sayac(1))

local function takas(p, q)
    return q, p, p + q
end
local r1, r2, r3 = takas(11, 22)
print("T6_MR:", r1, r2, r3)

local function fib(n)
    if n <= 1 then return n end
    return fib(n - 1) + fib(n - 2)
end
print("T6_FIB:", fib(8))
