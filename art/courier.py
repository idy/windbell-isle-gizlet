from math import sin, cos, pi, tau
from pathlib import Path
from struct import pack
import json


ROOT = Path(__file__).resolve().parents[1]
SCALE = 1.52 / 1010
CONTOURS = json.loads((ROOT/"art/sections.json").read_text())


def cheek(level, radius, front, depth, lateral, forward):
    samples=CONTOURS.get(str(level))
    if not samples or forward<=0.01 or level>369:
        return front+depth*forward
    target=abs(lateral)*samples[-1][0]*0.96
    upper=next((index for index,item in enumerate(samples) if item[0]>=target),len(samples)-1)
    start, end=samples[max(0,upper-1)],samples[upper]
    weight=max(0,(target-start[0])/max(0.001,end[0]-start[0]))
    profile=start[1]+(end[1]-start[1])*weight
    rounded=(profile-30.)/max(1.,samples[0][1]-30.)
    transfer=min(1.,forward*2.5)*min(1.,radius/65.)
    return front+depth*(forward+(rounded-forward)*transfer*0.44)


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
        count = sides * 2 if self.detailed else {18:12,12:8,10:6,8:6,6:4,4:4}[sides]
        if not self.detailed and sides==18:
            rows=[row for row in rows if row[1] not in (64,301,361)]
        elif not self.detailed and len(rows)>13:
            rows=[row for index,row in enumerate(rows) if index not in (4,9)]
        for index in range(count):
            rear = index >= count // 2 and back
            def point(row, column):
                east, down, front, radius, depth, center, level, half, *reverse = row
                phase = tau * column / count
                lateral = cos(phase)
                position = east + lateral * radius, down, front + sin(phase) * depth
                if bone==1 and sides==18:
                    relief=cheek(down,radius,front,depth,lateral,sin(phase))
                    weight=max(0, sin(phase))
                    ridge=max(0.,1-abs(lateral)*3.6)
                    nose=max(0,1-abs(down-321)/37)*ridge
                    socket=max(0,1-abs(down-282)/41)*max(0,1-abs(abs(lateral)-0.4)*3)
                    lips=max(0,1-abs(down-355)/15)*ridge
                    position=(east+lateral*radius,down,relief+weight*(nose*23-socket*7+lips*6))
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

    def head(self):
        self.tube(1, [
            (0,53,-12,0.1,0.1,469,75,0,1323,75,0),
            (0,64,-15,67,68,463,85,102,1321,93,105),
            (0,96,-18,123,122,459,132,196,1325,142,184),
            (0,145,-20,171,166,456,214,268,1325,225,266),
            (0,206,-21,196,188,454,331,319,1324,327,318),
            (0,243,-22,200,189,462,398,330,1328,397,327),
            (0,282,-16,182,169,470,477,315,1320,478,299),
            (0,301,-10,171,165,473,511,294,1324,510,282),
            (0,321,-2,158,163,474,551,278,1326,532,273),
            (0,335,4,150,157,476,572,246,1324,553,246),
            (0,355,14,131,147,476,605,207,1324,593,209),
            (0,361,20,117,139,475,618,180,1322,604,179),
            (0,369,25,109,132,475,633,157,1321,618,158),
            (0,388,51,78,98,475,663,99,1321,653,101),
            (0,400,82,42,52,475,684,40,1319,667,38),
            (0,404,104,0.1,0.1,475,686,0,1319,671,0)
        ],18)
        self.tube(0, [(0,346,0,44,46,284,387,26),(0,434,0,42,43,282,412,21)],8)
        for side in [-1,1]:
            def strand(rows, count=6):
                self.tube(1,[(east*side,down,front,width,depth,texture_x,level,half)
                             for east,down,front,width,depth,texture_x,level,half in rows],count)
            strand([(104,184,-104,38,27,1211,232,44),(144,242,-94,46,64,1168,338,56),
                    (173,292,-78,33,63,1115,473,43),(166,343,-76,28,41,1136,535,34),
                    (143,379,-68,0.1,0.1,1140,561,1)])
            strand([(112,159,-13,41,21,197,255,25),(175,201,-20,30,43,156,327,26),
                    (208,228,-39,18,24,140,345,14),(228,214,-53,0.1,0.1,128,352,1)])
            strand([(164,244,26,14,12,194,364,20),(170,280,38,34,41,182,450,31),
                    (151,314,59,28,49,212,513,30),(126,339,73,19,27,242,554,17),
                    (91,348,84,0.1,0.1,258,570,1)])
            strand([(133,279,-22,24,33,1219,437,26),(149,318,-21,31,56,1172,534,45),
                    (134,350,-22,27,40,1209,605,34),(105,372,-7,0.1,0.1,1254,646,0)])
            strand([(76,236,-142,29,20,1210,356,22),(91,303,-136,57,43,1222,501,54),
                    (83,351,-89,38,32,1266,581,47),(52,393,-56,1,1,1308,655,1)])
            strand([(144,360,-53,15,13,219,631,8),(158,381,-70,42,43,188,682,38),
                    (179,410,-74,57,54,169,718,68),(184,442,-64,46,47,159,764,54),
                    (165,469,-44,33,32,173,792,37),(139,480,-31,13,14,185,809,12),
                    (122,475,-28,0.1,0.1,208,809,1)],8)
            strand([(187,384,-61,7,9,167,688,4),(213,407,-47,20,16,129,717,19),
                    (224,445,-39,9,11,122,746,9),(217,464,-29,0.1,0.1,123,769,0)])
            strand([(145,341,-49,12,14,195,615,8),(151,362,-44,22,23,214,640,16),
                    (154,379,-54,14,12,214,645,7)],6)
            strand([(192,330,-48,22,10,131,582,11),(184,348,-42,37,18,149,603,38),
                    (175,365,-44,28,19,161,632,36),(166,368,-50,1,1,187,644,0)])
            strand([(141,357,-44,11,14,230,641,6),(124,381,-31,24,21,255,667,23),
                    (119,402,-34,16,12,266,700,16),(129,419,-29,1,1,270,718,0)])
        self.ribbon(1,[
            (0,78,-1,448,72,9,-4,1,6,0),(-16,48,1,421,42,7,-7,0,9,-7),
            (-52,30,1,365,19,2,7,1,2,7),(-86,35,4,297,21,1,3,0,0,2),
            (-122,54,4,234,64,1,2,0,0,1),(-131,80,5,215,99,1,0,1,0,1),
            (-121,94,4,221,109,0.1,0,0,0,0)
        ])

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
        self.head()
        self.clothes()
        self.limbs()
        self.vial()
        name = "courier-hd.mesh" if self.detailed else "courier.mesh"
        triangles = len(self.vertices) // 3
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
