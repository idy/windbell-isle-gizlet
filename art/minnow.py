"""Run in Blender with -- path/to/body-output."""

import json
import sys
from math import cos, sin, tau
from pathlib import Path
from struct import Struct, pack

import bpy

ART=Path(__file__).resolve().parent
ROOT=ART.parent
sys.path.insert(0,str(ART))
sys.dont_write_bytecode=True
from shared_head import child_point, child_triangles, registration

VERTEX=Struct("<5fB")
SCALE=0.73/650
HEAD_SCALE=1.07
HEAD_DROP=32


def face_points(detailed):
    jaw=[(133,170),(360,159),(392,132),(418,117),(444,103),(467,79),(480,48),(486,16)]
    for rear,points in child_triangles(detailed):
        if min(point[1] for point in points)>=38 or (rear and points[0][1]>-49):
            continue
        for across,height,front,lateral in points:
            x,y,z=child_point(across,height,front)
            down=304+HEAD_DROP-y*HEAD_SCALE
            # Only the painted expression has its own registration.
            row,=registration([(-81.4,486),(-62,434),(-49,396),(-29,360),(3,300),(96,133)],height)
            limit,=registration(jaw,row)
            column=340+max(-limit,min(limit,across*2.32))
            if rear:
                row=486+(row-486)*abs(lateral)
            yield (x*HEAD_SCALE*SCALE,(1170-down)*SCALE,(z*HEAD_SCALE-6)*SCALE,column/1312,row/1199,1)


class StrawHat:
    def __init__(self,high):
        self.high=high
        self.data=[]

    def rings(self,steps,levels):
        count=steps*2 if self.high else {4:4,8:6,12:8,16:12}[steps]
        for index in range(count):
            def point(row,slot,front):
                east,down,forward,radius,depth,center,level,span,back,reverse,half=row
                angle=tau*slot/count
                across=cos(angle)
                column=center+across*span if front else back-across*half
                projected=level if front else reverse
                if steps==16:
                    # The red hatband curves in opposite directions in the two paintings.
                    bend = 14 if front else -12
                    projected+=across*across*(bend if down in (124,161,176) else 3)
                return ((east+across*radius)*SCALE,(1170-down-HEAD_DROP)*SCALE,(forward+depth*sin(angle))*SCALE,
                        column/1312,projected/1199,1)
            for first,last in zip(levels,levels[1:]):
                # Switch whole strips to the nape texture below the ears. Interpolating
                # between atlas panels draws a second set of cheeks on the hair.
                front_band=index<count//2 and not (steps==12 and first[1]>=355)
                corners=[point(first,index,front_band),point(first,index+1,front_band),
                         point(last,index+1,front_band),point(last,index,front_band)]
                self.data.extend(corners[slot] for slot in (0,1,2,0,2,3))

    def accessories(self):
        # The solid hat covers the crown. Spend those triangles under the jaw.
        self.rings(12,[
            (0,211,-31,217,221,334,216,180,987,341,191),
            (0,260,-51,227,199,340,265,226,987,345,209),
            (0,312,-58,201,178,340,313,208,987,361,200),
            (0,355,-54,177,141,340,351,183,987,394,175),
            (0,410,-46,153,120,340,411,136,987,426,146),
            (0,438,-38,105,86,340,440,102,987,450,97),
            (0,454,-35,1,2,340,467,0,987,472,0)])
        for side in [-1,1]:
            self.rings(4,[
                (side*141,364,40,1,1,181,405,0,180,406,0),
                (side*146,392,52,18,21,184,416,12,183,419,12),
                (side*126,412,53,1,1,195,435,0,192,430,0)])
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
            (0,42,-18,92,87,327,47,74,984,52,57),
            (0,78,-17,159,146,331,78,127,988,84,101),
            (0,124,-17,193,184,331,93,169,988,138,139),
            (0,161,-17,202,198,332,120,174,988,180,155),
            (0,176,-17,210,207,332,129,173,988,204,156),
            (0,198,-15,270,269,334,143,120,985,248,187),
            (0,215,-14,307,290,334,151,116,984,269,229),
            (0,224,-14,308,292,330,155,104,982,287,254),
            (0,222,-14,190,189,46,276,21,692,266,15)])
        # The torso already extends above the collar. Stop the neck inside it.
        self.rings(8,[
            (0,409,0,51,52,340,462,28,340,462,28),
            (0,470,0,31,32,340,481,19,340,481,19)])
        return self.data


def build(work,detailed):
    size="hd" if detailed else "lite"
    name="minnow-hd" if detailed else "minnow"
    points=list(VERTEX.iter_unpack((work/f"minnow-{size}.body").read_bytes()))
    points.extend(face_points(detailed))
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
    work,=map(Path,sys.argv[sys.argv.index("--")+1:])
    bpy.ops.wm.read_factory_settings(use_empty=True)
    build(work,False)
    export(*build(work,True))
