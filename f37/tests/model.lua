-- Звідки взялись model.ply і model.glb: тор, намальований цим скриптом, чужого в них нема. Ліцензія та сама, що в усього
-- проєкту (GPL-3.0-only). Текстура - шахівниця 16x16:
--   ffmpeg -f lavfi -i "color=0xffb02e:s=16x16,drawbox=0:0:8:8:0x205080:fill,drawbox=8:8:8:8:0x205080:fill" -frames:v 1 t.png
--   luajit model.lua ТЕКА t.png
-- Маленькі пробні моделі: тор у PLY (big endian) і тор з текстурою, вузлами та номерами по 16 бітів у GLB.
local ffi=require"ffi"
local dir=arg[1]
local function le(ct,v) return ffi.string(ffi.new(ct.."[1]",v),ffi.sizeof(ct)) end
local n,m=12,8
local P,N,U,F={}, {}, {}, {}
for i=0,n do for j=0,m do
  local a,b=i/n*2*math.pi,j/m*2*math.pi
  P[#P+1]={(1+.4*math.cos(b))*math.cos(a),.4*math.sin(b),(1+.4*math.cos(b))*math.sin(a)}
  N[#N+1]={math.cos(b)*math.cos(a),math.sin(b),math.cos(b)*math.sin(a)}
  U[#U+1]={i/n*3,j/m}
end end
for i=0,n-1 do for j=0,m-1 do local a=i*(m+1)+j; F[#F+1]={a,a+1,a+m+1}; F[#F+1]={a+1,a+m+2,a+m+1} end end
local o={"ply\nformat binary_big_endian 1.0\ncomment torus\nelement vertex "..#P.."\nproperty float x\nproperty float y\nproperty float z\nproperty float nx\nproperty float ny\nproperty float nz\nelement face "..#F.."\nproperty list uchar int vertex_indices\nend_header\n"}
for i=1,#P do for _,t in ipairs{P[i],N[i]} do for k=1,3 do o[#o+1]=le("float",t[k]):reverse() end end end
for _,f in ipairs(F) do o[#o+1]="\3" for k=1,3 do o[#o+1]=le("int32_t",f[k]):reverse() end end
local h=io.open(dir.."/model.ply","wb"); h:write(table.concat(o)); h:close()
local function flat(T,ct,w) local r={} for _,t in ipairs(T) do for k=1,w do r[#r+1]=le(ct,t[k]) end end return table.concat(r) end
local png=io.open(arg[2],"rb"):read("*a")
local parts={flat(P,"float",3),flat(N,"float",3),flat(U,"float",2),flat(F,"uint16_t",3),png}
local views,at={},0
for i,p in ipairs(parts) do local pad=(-#p)%4; views[i]=string.format('{"buffer":0,"byteOffset":%d,"byteLength":%d}',at,#p); parts[i]=p..("\0"):rep(pad); at=at+#p+pad end
local js=string.format([[{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"children":[1,2],"rotation":[0.3,0,0,0.954]},{"mesh":0},{"mesh":0,"translation":[0,1.2,0],"scale":[0.5,0.5,0.5]}],"meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2},"indices":3,"material":0}]}],"materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicFactor":0.1,"roughnessFactor":0.4}}],"textures":[{"source":0,"sampler":0}],"samplers":[{"wrapT":33648}],"images":[{"bufferView":4,"mimeType":"image/png"}],"accessors":[{"bufferView":0,"componentType":5126,"count":%d,"type":"VEC3"},{"bufferView":1,"componentType":5126,"count":%d,"type":"VEC3"},{"bufferView":2,"componentType":5126,"count":%d,"type":"VEC2"},{"bufferView":3,"componentType":5123,"count":%d,"type":"SCALAR"}],"bufferViews":[%s],"buffers":[{"byteLength":%d}]}]],#P,#P,#P,#F*3,table.concat(views,","),at)
js=js..(" "):rep((-#js)%4)
local bin=table.concat(parts)
local u=function(v) return le("uint32_t",v) end
local h=io.open(dir.."/model.glb","wb"); h:write("glTF",u(2),u(12+8+#js+8+#bin),u(#js),"JSON",js,u(#bin),"BIN\0",bin); h:close()
