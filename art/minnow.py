"""Run in Blender with -- path/to/avatar.vrm path/to/body-output."""

import json
from math import cos, sin, tau
from pathlib import Path
from struct import pack, Struct
import sys

import bpy
import bmesh

ART=Path(__file__).resolve().parent
ROOT=ART.parent
sys.path.insert(0,str(ART))
sys.dont_write_bytecode=True
from minnow_body import simplify
from retarget import Face

VERTEX=Struct("<5fB")
SCALE=0.73/650


def face_points(base, detailed):
    head=bmesh.new()
    lookup={}
    for first,second,third in zip(base.skin[::3],base.skin[1::3],base.skin[2::3]):
        face=[]
        for key, in (first,second,third):
            if key not in lookup:
                east,up,depth=base.face[key]
                lookup[key]=head.verts.new((-east*1000,up*1000,-depth*1000))
            face.append(lookup[key])
        head.faces.new(face)
    bmesh.ops.remove_doubles(head,verts=list(head.verts),dist=0.04)
    bmesh.ops.holes_fill(head,edges=[edge for edge in head.edges if edge.is_boundary])
    bmesh.ops.triangulate(head,faces=list(head.faces))
    triangles=simplify(head,900 if detailed else 136)
    for triangle in triangles:
        for east,up,depth in triangle:
            height=492-(up-1059.2)*1.91
            cheek=max(0,min(1,(height-358)/94))
            across=east*2.06*(1.04+0.18*cheek)
            chin=max(0,min(1,(height-408)/84))
            lower=height-18*chin*chin
            fullness=max(0,1-abs(height-423)/78)*max(0,1-abs(abs(east)-34)/37)
            profile=(depth-9)*2.34+12*fullness+chin*4
            eye=max(0.,1.-abs(height-355)/42)
            bridge=max(0.,1.-abs(height-394)/29)
            projection=max(0.,min(1.,(depth-31)/28))
            forward=profile+projection*(eye*14-bridge*12-6*max(0.,1.-abs(height-403)/30))
            forward-=max(0,1-abs(height-405)/23)*max(0,1-abs(east)/14)*4
            texture_y=height+7*max(0.,1.-abs(height-430)/45)
            yield (across*SCALE,(1170-lower)*SCALE,forward*SCALE,(340+east*2.04)/1312,texture_y/1199,1)


class StrawHat:
    def __init__(self,high):
        self.high=high
        self.data=[]

    def rings(self,steps,levels):
        count=steps*2 if self.high else {4:4,8:6,12:8,16:12}[steps]
        for index in range(count):
            def point(row,slot):
                east,down,forward,radius,depth,center,level,span,back,reverse,half=row
                angle=tau*slot/count
                across=cos(angle)
                front=index<count//2
                column=center+across*span if front else back-across*half
                projected=level if front else reverse
                if steps==16:
                    projected=level+across*across*(14 if down in (124,161,176) else 3)
                    if not front and down<222:
                        column=center-span*(0.56+0.44*abs(across))
                return ((east+across*radius)*SCALE,(1170-down)*SCALE,(forward+depth*sin(angle))*SCALE,
                        column/1312,projected/1199,1)
            for first,last in zip(levels,levels[1:]):
                corners=[point(first,index),point(first,index+1),point(last,index+1),point(last,index)]
                self.data.extend(corners[slot] for slot in (0,1,2,0,2,3))

    def accessories(self):
        self.rings(12,[
            (0,75,-26,26,24,337,161,22,987,327,15),
            (0,137,-27,185,169,334,208,140,987,329,154),
            (0,211,-31,217,221,334,216,180,987,341,191),
            (0,260,-36,227,228,335,255,207,987,345,209),
            (0,312,-47,201,205,337,311,179,987,361,200),
            (0,355,-54,177,141,335,351,154,987,394,175),
            (0,414,-39,155,130,338,411,136,987,426,146),
            (0,454,-30,121,102,338,440,102,987,463,97),
            (0,469,-25,1,2,338,467,0,987,472,0)])
        for side in [-1,1]:
            self.rings(4,[
                (side*119,362,78,1,1,181,405,0,180,406,0),
                (side*139,399,81,29,43,184,416,14,183,419,12),
                (side*126,430,72,1,1,195,435,0,192,430,0)])
            for step in range(2 if self.high else 1):
                offset=step*78
                self.rings(4,[
                    (side*130,197,46-offset,37,36,168,221,29,1136,324,21),
                    (side*179,266,66-offset,56,70,174,254,39,1137,345,30),
                    (side*188,325,76-offset,42,59,159,288,18,1145,394,25),
                    (side*165,373,62-offset,25,49,160,317,15,1144,422,15),
                    (side*141,414,99-offset,1,1,148,362,1,1136,426,1)])
        self.rings(16,[
            (0,18,-19,1,1,327,38,0,983,33,0),
            (0,42,-18,92,87,327,47,74,984,52,77),
            (0,78,-17,159,146,331,78,127,988,84,139),
            (0,124,-17,193,184,331,93,169,988,126,159),
            (0,161,-17,202,198,332,120,174,988,206,173),
            (0,176,-17,210,207,332,129,173,988,215,171),
            (0,198,-15,270,269,334,143,120,985,248,187),
            (0,215,-14,307,290,334,151,116,984,269,229),
            (0,224,-14,308,292,330,155,104,982,287,254),
            (0,222,-14,190,189,46,276,21,692,266,15)])
        self.rings(8,[
            (0,431,0,51,52,342,465,29,978,465,21),
            (0,525,0,29,37,342,503,22,978,505,17)])
        return self.data


def build(source,work,detailed):
    size="hd" if detailed else "lite"
    name="minnow-hd" if detailed else "minnow"
    points=list(VERTEX.iter_unpack((work/f"minnow-{size}.body").read_bytes()))
    points.extend(face_points(source,detailed))
    points.extend(StrawHat(detailed).accessories())
    pivots=json.loads((work/"minnow-joints.json").read_text())
    count=len(points)//3
    print(name,count,"triangles")
    assert count<=(5600 if detailed else 1200)
    with (ROOT/"assets/models"/f"{name}.mesh").open("wb") as stream:
        stream.write(pack("<I",len(pivots)))
        for pivot in pivots:
            stream.write(pack("<3f",*pivot))
        stream.write(pack("<I",len(points)))
        for point in points:
            stream.write(VERTEX.pack(*point))
    return points,pivots


def export(vertices,pivots):
    scene=bpy.context.scene
    positions=[]
    groups={}
    faces=[]
    indices={}
    for first in range(0,len(vertices),3):
        face=[]
        for east,height,forward,_,_,bone in vertices[first:first+3]:
            key=(east,height,forward,bone)
            if key not in indices:
                groups.setdefault(bone,[]).append(len(positions))
                indices[key]=len(positions)
                positions.append((east,-forward,height))
            face.append(indices[key])
        faces.append(face)
    mesh=bpy.data.meshes.new("Minnow")
    mesh.from_pydata(positions,[],faces,shade_flat=False)
    if mesh.validate():
        raise ValueError("Invalid Minnow mesh")
    layer=mesh.uv_layers.new(name="Paint")
    for point,source in zip(layer.uv,vertices):
        point.vector=(source[3],1-source[4])
    model=bpy.data.objects.new("Minnow",mesh)
    scene.collection.objects.link(model)
    surface=bpy.data.materials.new("Minnow")
    surface.use_nodes=True
    image=surface.node_tree.nodes.new("ShaderNodeTexImage")
    image.image=bpy.data.images.load(str(ART/"minnow.png"))
    image.image.pack()
    image.image.filepath_raw="//minnow.png"
    shader=surface.node_tree.nodes.get("Principled BSDF")
    surface.node_tree.links.new(image.outputs["Color"],shader.inputs["Base Color"])
    mesh.materials.append(surface)
    rig=bpy.data.armatures.new("Minnow")
    bones=bpy.data.objects.new("Controls",rig)
    scene.collection.objects.link(bones)
    bpy.context.view_layer.objects.active=bones
    bpy.ops.object.mode_set(mode="EDIT")
    joints={}
    names=["Root","Head","Arm.L","Arm.R","Hip.L","Hip.R","","","Shin.L","Shin.R"]
    for slot in sorted(groups):
        bone=rig.edit_bones.new(names[slot])
        east,height,front=pivots[slot]
        bone.head=(east,-front,height)
        if slot<2:
            bone.tail=(east,-front,height+0.21)
        else:
            bone.tail=(east+(1 if slot%2==0 else -1)*(0.16 if slot<4 else 0.019),-front,height-0.17)
        if slot:
            bone.parent=joints[slot-4 if slot>=8 else 0]
        joints[slot]=bone
    bpy.ops.object.mode_set(mode="OBJECT")
    for slot,indices in groups.items():
        model.vertex_groups.new(name=names[slot]).add(indices,1.0,"REPLACE")
    model.parent=bones
    model.modifiers.new("Armature","ARMATURE").object=bones
    for name in ["Head","Arm.L","Arm.R"]:
        bone=bones.pose.bones[name]
        bone.rotation_mode="XYZ"
        for frame,swing in [(1,0.),(17,1.),(33,0.),(49,-1.),(65,0.)]:
            bone.rotation_euler[0]=swing*0.073
            bone.rotation_euler[1]=swing*(0.15 if name=="Head" else 0.06)
            bone.keyframe_insert("rotation_euler",frame=frame)
    scene.frame_end=65
    scene.frame_set(1)
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(ART/"minnow.blend"),compress=True,relative_remap=False)
    bpy.ops.export_scene.gltf(filepath=str(ART/"minnow.glb"),export_format="GLB",export_yup=True)


if __name__=="__main__":
    source,work=map(Path,sys.argv[sys.argv.index("--")+1:])
    base=Face(source)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    build(base,work,False)
    export(*build(base,work,True))
