"""Extract a compact expression rig from the CC0 VRoid base. See assets/ASSETS.md."""

import hashlib
import json
from pathlib import Path
import struct
import sys

ROOT = Path(__file__).resolve().parents[1]
DIGEST = "6f7bd88c229e5eb5b4a789fb79bc8072d701cbe7a113f8cdc64c28e8032d7868"


class Face:
    def __init__(self, path):
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != DIGEST:
            raise ValueError("Expected the documented VRoid base mesh revision")
        start = 20 + struct.unpack_from("<I", data, 12)[0]
        self.doc = json.loads(data[20:start])
        self.blob = memoryview(data)[start+8:]
        if self.doc["extensions"]["VRM"]["meta"]["licenseName"] != "CC0":
            raise ValueError("Unexpected VRM license")
        primitives = self.doc["meshes"][0]["primitives"]
        self.face = self.read(primitives[0]["attributes"]["POSITION"])
        self.keys = dict(zip(primitives[0]["extras"]["targetNames"], primitives[0]["targets"]))

    def read(self, index):
        attr = self.doc["accessors"][index]
        view = self.doc["bufferViews"][attr["bufferView"]]
        start = view.get("byteOffset", 0) + attr.get("byteOffset", 0)
        fmt = {5126:"<3f",5123:"<H",5125:"<I"}[attr["componentType"]]
        end = start + struct.calcsize(fmt)*attr["count"]
        return list(struct.iter_unpack(fmt,self.blob[start:end]))

    def expression(self, name):
        if name == "neutral":
            return self.face
        delta = self.read(self.keys["Face.M_F00_000_00_Fcl_"+name]["POSITION"])
        return [[base+shift for base,shift in zip(vertex,move)] for vertex,move in zip(self.face,delta)]


def extract(path):
    base=Face(path)
    upper=[648,635,631,643]
    lower=[648,619,612,643]
    lip_top=[1936,1946,1948,1951]
    lip_bottom=[1970,1957,1950,1951]
    brow=[1227,1179,1191,1204]
    rows=[]
    for name in ["neutral","EYE_Close","EYE_Joy","EYE_Angry","EYE_Sorrow","EYE_Surprised",
                 "BRW_Angry","BRW_Joy","BRW_Sorrow","BRW_Surprised",
                 "MTH_Fun","MTH_Joy","MTH_Sorrow","MTH_Surprised","MTH_A","MTH_U"]:
        mesh=base.expression(name)
        for group,midpoint in [(upper,1125),(lower,1125),(brow,1150),(lip_top,1085),(lip_bottom,1085)]:
            rows.extend(midpoint-mesh[index][1]*1000 for index in group)
        rows.extend((mesh[1951][0]*1000, (base.face[1869][1]-mesh[1869][1])*1000,
                     (base.face[1869][2]-mesh[1869][2])*1000,mesh[632][0]*1000))
    (ROOT/"assets/models/facial.rig").write_bytes(struct.pack("<"+"f"*len(rows),*rows))


if __name__=="__main__":
    extract(Path(sys.argv[1]))
