from math import sin, cos, pi, tau
from pathlib import Path
from struct import pack
import sys

sys.dont_write_bytecode = True
from plaits import head


ROOT = Path(__file__).resolve().parents[1]
SCALE = 1.52 / 1010


def world(east, down, front):
    return east * SCALE, (1010 - down) * SCALE, front * SCALE


class Courier:
    def __init__(self, detailed):
        self.detailed = detailed
        self.vertices = []
        self.pivots = [(0, 0, 0), world(0, 399, 0), world(106, 465, 0), world(-106, 465, 0),
                       world(65, 679, 0), world(-65, 679, 0), world(73, 426, -34),
                       world(119, 619, 88), world(85, 789, 4), world(-85, 789, 4)]
        self.pivots += [self.pivots[1]] * 5

    def facet(self, bone, *points):
        for indices in ((0, 1, 2), (0, 2, 3))[:len(points)-2]:
            for index in indices:
                position, texel = points[index]
                level = texel[1]+(1024 if bone==1 else 0)
                self.vertices.append((*world(*position),texel[0]/2048,level/2048,bone))

    def tube(self, bone, rows, sides, back=True):
        if not self.detailed and bone==1 and rows[0][1] in (384,279):
            return
        count = sides * 2 if self.detailed else {12:8,10:6,8:6,6:4,4:4}[sides]
        if not self.detailed and len(rows)>13:
            rows=[row for index,row in enumerate(rows) if index not in (4,9)]
        for index in range(count):
            rear = index >= count // 2 and back
            def point(row, column):
                east, down, front, radius, depth, center, level, half, *reverse = row
                phase = tau * column / count
                lateral = cos(phase)
                position = east + lateral * radius, down, front + sin(phase) * depth
                if rear and reverse:
                    center, level, half = reverse
                    lateral = -lateral
                return position, (center + lateral * half, level)
            for upper, lower in zip(rows, rows[1:]):
                self.facet(bone, point(upper, index), point(lower, index),
                           point(lower, index+1), point(upper, index+1))

    def ribbon(self, bone, rows):
        def edges(row):
            east, down, front, texture_x, texture_y, across, height, depth, texel_x, texel_y = row
            return [((east+across*sign, down+height*sign, front+depth*sign),
                     (texture_x+texel_x*sign, texture_y+texel_y*sign)) for sign in (-1, 1)]
        for first, second in zip(rows, rows[1:]):
            left, right = edges(first)
            below, across = edges(second)
            self.facet(bone, left, below, across, right)

    def clothes(self):
        self.tube(0,[
            (0,411,0,63,61,273,421,48),(0,454,0,116,84,274,457,81),
            (0,540,0,119,95,275,536,103),(0,571,0,109,89,275,563,102),
            (0,596,0,114,95,275,584,94,1270,590,84),
            (0,624,0,126,104,268,623,69,1270,623,106),
            (0,665,0,143,118,252,657,87,1270,663,132),
            (0,679,0,135,108,255,672,65,1270,676,86),
            (0,681,0,81,70,270,689,79,1270,689,76)
        ],12)
        self.tube(0,[(0,640,0,117,86,255,646,72),(0,690,0,119,97,263,699,86,1270,691,86),
                     (0,721,0,97,89,226,703,36,1270,698,78)],10)
        rows=[(419,85,78,425,76),(440,109,99,442,88),(472,133,112,474,122),
              (516,165,132,516,146),(556,190,148,552,175),(589,196,155,582,178),
              (601,191,151,593,168)]
        count=14 if self.detailed else 7
        for rear in [True,False]:
            def vertex(level,step):
                down,width,depth,pixel,half=rows[level]
                portion=step/count*2.-1.
                edge=portion*portion
                drape=(down-419)/182
                arc=cos(portion*pi/2.)
                turn=sin(portion*pi/2.)
                start=31*rear
                wave=cos(portion*10)*drape*5
                tip=(1.-arc)*drape
                position=width*turn,down-63*tip+start*arc*drape+wave,(-1 if rear else 1)*(depth*arc+wave)
                if rear:
                    uv=1269-half*turn, pixel+31*arc*drape-51*tip
                else:
                    uv=282+half*turn, pixel-56*tip
                return position,uv
            for index in range(count):
                for level in range(len(rows)-1):
                    points=[vertex(level,index),vertex(level+1,index),vertex(level+1,index+1),vertex(level,index+1)]
                    if rear:
                        points.reverse()
                    self.facet(0,*points)
        self.tube(0,[(0,387,3,69,61,270,411,50,1260,402,50),
                     (0,402,3,88,82,270,425,73,1260,412,69),
                     (0,428,9,99,105,271,432,78,1260,423,78),
                     (0,454,20,82,96,273,447,66,1260,435,63),
                     (0,472,27,54,91,270,456,52,1260,440,41)],10)
        self.tube(0,[(0,458,124,1,5,288,459,1),(0,465,130,17,15,288,466,12),
                     (0,480,131,20,20,288,479,18),(0,495,131,13,15,288,493,12),
                     (0,500,126,1,3,288,496,1)],8)
        self.tube(6,[(85,411,0,8,10,358,416,6),(88,427,1,20,22,356,426,10),
                     (85,445,0,4,11,354,436,2)],8)
        for tail in [0,1]:
            def scarf(row):
                east,down,front,width,texture_x,level,slope=row
                return east,down,front,texture_x,level,slope,width,3,slope,width*0.8
            if tail==0:
                path=[(86,425,-16,9,362,429,0),(125,425,-59,14,394,432,1),
                      (168,413,-93,22,426,423,0),(200,411,-111,15,457,421,-4),
                      (226,431,-116,1,475,425,0)]
            else:
                path=[(83,429,-14,6,362,430,1),(116,452,-43,14,392,454,-6),
                      (163,478,-83,22,429,470,-8),(192,482,-98,13,457,482,-8),
                      (222,502,-129,1,469,495,0)]
            self.ribbon(6,[scarf(row) for row in path])

    def limbs(self):
        for side in [-1,1]:
            arm=2 if side==1 else 3
            thigh=4 if side==1 else 5
            shin=8 if side==1 else 9
            self.tube(arm,[(side*east,down,front,radius,radius,texture_x,max(573,min(619,down)),half)
                           for down,east,front,radius,texture_x,half in [
                               (457,105,0,23,432,8),(485,126,2,39,433,10),
                               (536,151,10,34,432,10),(564,174,17,27,434,10),
                               (592,192,28,22,452,9),(608,201,38,28,468,12),
                               (625,211,44,21,469,8),(640,216,45,0.1,462,1)]],8)
            for digit in range(3 if self.detailed else 0):
                self.tube(arm,[(side*(207+digit*9),608,33-8*digit,9,9,466,607,5),
                               (side*(210+digit*11),630-5*digit,49-10*digit,9,10,470,617,6),
                               (side*(213+digit*13),646-7*digit,52-8*digit,0.1,1,473,621,1)],4)
            def leg(data):
                down,east,radius,front,depth,level,half=data
                center = 273+side*east if down>756 else 1270-side*east
                return (side*east,down,front,radius,depth,center,level,half,1270-side*east,level,half)
            self.tube(thigh,[leg(row) for row in [
                (654,62,57,0,66,690,48),(683,68,65,0,87,684,48),
                (704,73,72,0,87,706,59),(743,78,69,0,86,742,54),
                (756,79,65,1,80,747,54),(757,79,41,2,43,770,25),
                (789,86,37,3,42,791,24),(815,90,32,1,37,815,23)]],10)
            self.tube(shin,[leg(row) for row in [
                (771,81,34,3,35,773,20),(792,86,37,2,42,793,24),
                (832,95,37,-5,40,832,20),(842,99,40,-7,44,843,20),
                (875,104,41,-8,46,866,22),(879,106,58,-9,60,881,39),
                (912,108,55,-6,59,909,46),(930,109,51,9,70,930,46),
                (956,111,58,26,93,953,49),(978,112,63,27,104,973,53),
                (987,112,65,27,104,987,55),(1003,112,64,27,103,1000,50),
                (1010,112,55,27,98,1005,45),(1010,112,0.1,27,0.1,1006,0)]],10)

    def vial(self):
        self.tube(7,[(108,606,100,6,6,355,612,5),(113,622,107,19,19,358,623,14),
                     (119,641,117,17,17,362,639,13),(127,651,125,28,28,376,652,20),
                     (132,671,131,37,37,378,671,32),(134,696,132,28,27,380,693,23),
                     (134,709,130,0.1,0.1,380,704,1)],10)

    def save(self):
        head(self)
        self.clothes()
        self.limbs()
        self.vial()
        name = "courier-hd.mesh" if self.detailed else "courier.mesh"
        triangles = len(self.vertices) // 3
        assert triangles <= (6500 if self.detailed else 2000)
        print(name, triangles)
        output = ROOT / "assets" / "models" / name
        with output.open("wb") as stream:
            stream.write(pack("<I",len(self.pivots)))
            for point in self.pivots:
                stream.write(pack("<3f",*point))
            stream.write(pack("<I",len(self.vertices)))
            for vertex in self.vertices:
                stream.write(pack("<5fB",*vertex))


if __name__ == "__main__":
    Courier(True).save()
    Courier(False).save()
