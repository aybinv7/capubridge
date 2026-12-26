"""Desk scene: dim base render, one light pass per picture position, and the camera and screen corners as JSON."""
import bpy, math, sys, json, os
from mathutils import Matrix, Vector, Euler
a=sys.argv[sys.argv.index('--')+1:]
LAYOUT,W,H,SPP,WHAT,OUT=a[0],int(a[1]),int(a[2]),int(a[3]),a[4],a[5]
HERE=os.path.dirname(os.path.abspath(__file__))
bpy.ops.wm.read_factory_settings(use_empty=True)
S=bpy.context.scene; bpy.ops.preferences.addon_enable(module='cycles')
S.render.engine='CYCLES'; S.cycles.device='CPU'; S.cycles.samples=SPP; S.cycles.use_denoising=True
S.cycles.max_bounces=5; S.cycles.diffuse_bounces=2; S.cycles.glossy_bounces=4; S.cycles.caustics_reflective=False; S.cycles.caustics_refractive=False; S.cycles.sample_clamp_indirect=4
S.render.resolution_x=W; S.render.resolution_y=H; S.view_settings.view_transform='Standard'; S.render.image_settings.file_format='PNG'; S.render.image_settings.color_depth='16'; S.render.image_settings.color_mode='RGBA'; S.render.film_transparent=True

LAY={
 'wide':dict(laptop=((1.02,.75,0),-12),phone=((-1.5,-1.45,.045),15),cam=(-.1,-7.6,2.25),look=(-.1,0,1.36),lens=44.6),
 'tall':dict(laptop=((.1,1.5,0),-6),phone=((-.62,-1.9,.045),12),cam=(0,-10.4,3.6),look=(0,.2,1.75),lens=40),
}[LAYOUT]

def mat(name,color,rough,metal=0,coat=0,spec=.5):
    m=bpy.data.materials.new(name); m.use_nodes=True; b=m.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value=color+(1,); b.inputs['Roughness'].default_value=rough; b.inputs['Metallic'].default_value=metal
    b.inputs['Coat Weight'].default_value=coat; b.inputs['Specular IOR Level'].default_value=spec; return m
M=dict(alu=mat('alu',(.30,.305,.32),.34,1),alu2=mat('alu2',(.27,.275,.29),.42,1),key=mat('key',(.012,.012,.014),.5),well=mat('well',(.006,.006,.007),.6),
 glass=mat('glass',(.002,.002,.003),.16,0,0,.5),frame=mat('frame',(.16,.155,.15),.26,1),legend=mat('legend',(.5,.5,.5),.6),stone=mat('stone',(.035,.035,.04),.7),groove=mat('groove',(.02,.02,.022),.7))

def rrect(w,h,r,seg=14):
    p=[]
    for cx,cy,s in ((w/2-r,h/2-r,0),(-w/2+r,h/2-r,1),(-w/2+r,-h/2+r,2),(w/2-r,-h/2+r,3)):
        for i in range(seg+1):
            t=math.pi/2*(s+i/seg); p.append((cx+r*math.cos(t),cy+r*math.sin(t)))
    return p
def solid(name,w,h,r,z0,z1,m,bevel=0,parent=None,at=(0,0,0),seg=14):
    p=rrect(w,h,r,seg); n=len(p); v=[(x,y,z0) for x,y in p]+[(x,y,z1) for x,y in p]
    f=[tuple(range(n-1,-1,-1)),tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)]
    me=bpy.data.meshes.new(name); me.from_pydata(v,[],f); o=bpy.data.objects.new(name,me); S.collection.objects.link(o); me.materials.append(m)
    if bevel:
        b=o.modifiers.new('b','BEVEL'); b.width=bevel; b.segments=4; b.limit_method='ANGLE'; b.angle_limit=math.radians(50); b.harden_normals=False
    for q in me.polygons: q.use_smooth=len(q.vertices)==4
    o.location=at; o.parent=parent; return o
def empty(name,loc,rot,parent=None):
    o=bpy.data.objects.new(name,None); S.collection.objects.link(o); o.location=loc; o.rotation_euler=rot; o.parent=parent; return o

(lx,ly,lz),yaw=LAY['laptop']; L=empty('laptop',(lx,ly,lz),(0,0,math.radians(yaw)))
BW,BD=3.12,2.16
solid('base',BW,BD,.12,.022,.135,M['alu'],.022,L)
for sx in (-1,1):
    for sy in (-1,1): solid('foot',.22,.06,.03,0,.024,M['well'],0,L,(sx*1.25,sy*.92,0))
KW,KD=2.76,1.13; ky=.38
solid('well',KW+.05,KD+.05,.05,.135,.1362,M['well'],0,L,(0,ky,0))
rows=[([1.0]*14,.55,["esc"]+["F%d"%i for i in range(1,13)]+["" ]),
 ([1]*13+[1.55],1,list("`1234567890-=")+[""]),([1.55]+[1]*13,1,[""]+list("QWERTYUIOP[]\\")),
 ([1.85]+[1]*11+[1.75],1,[""]+list("ASDFGHJKL;'")+[""]),([2.35]+[1]*10+[2.3],1,[""]+list("ZXCVBNM,./")+[""]),
 ([1.05,1.05,1.05,1.3,5.6,1.3,1.05,1,1,1],1,[""]*10)]
unit=KD/5.55; y=ky+KD/2; gap=.03
for ws,hr,labels in rows:
    h=unit*hr; tot=sum(ws); x=-KW/2
    for kw,lab in zip(ws,labels):
        wv=KW*kw/tot; k=solid('k',wv-gap,h-gap,.022,.1362,.152,M['key'],.004,L,(x+wv/2,y-h/2,0),seg=4)
        if len(lab)==1:
            c=bpy.data.curves.new('t','FONT'); c.body=lab; c.size=.075; c.align_x='CENTER'; c.align_y='CENTER'; t=bpy.data.objects.new('t',c); S.collection.objects.link(t); t.parent=L; t.location=(x+wv/2,y-h/2,.1525); c.materials.append(M['legend'])
        x+=wv
    y-=h
solid('padline',1.262,.782,.052,.135,.1356,M['groove'],0,L,(0,-.66,0)); solid('pad',1.25,.77,.048,.135,.1362,M['alu2'],0,L,(0,-.66,0))
hinge=empty('hinge',(0,BD/2-.045,.125),(math.radians(90-19),0,0),L)
bpy.ops.mesh.primitive_cylinder_add(radius=.043,depth=2.5,vertices=48,rotation=(0,math.pi/2,0)); c=bpy.context.object; c.parent=L; c.location=(0,BD/2-.045,.122); c.data.materials.append(M['well'])
LH=2.06
solid('lid',BW,LH,.12,-.05,0,M['alu'],.018,hinge,(0,LH/2+.02,0)); solid('bezel',BW-.03,LH-.03,.108,0,.004,M['glass'],0,hinge,(0,LH/2+.02,0))
SW,SH=3.0,1.875; LS=empty('laptopScreen',(0,LH/2+.045,.0045),(0,0,0),hinge)

(px,py,pz),yaw=LAY['phone']; lean=13
P=empty('phone',(px,py,pz),(math.radians(90-lean),0,math.radians(yaw)))
PW,PH=.76,1.6
body=solid('body',PW,PH,.14,-.085,0,M['frame'],.02,P,(0,PH/2+.022,0)); solid('front',PW-.022,PH-.022,.13,0,.004,M['glass'],.003,P,(0,PH/2+.022,0))
for yy,hh in ((1.18,.2),(.9,.12)): solid('btn',.012,hh,.004,-.06,-.025,M['frame'],0,P,(PW/2+.004,yy,0),seg=3)
PSW,PSH=.706,1.546; PS=empty('phoneScreen',(0,PH/2+.022,.0045),(0,0,0),P)
be=empty('be',(px,py,0),(0,0,math.radians(yaw))); solid('plate',.66,.86,.1,.0,.035,M['alu2'],.01,be,(0,.2,0)); solid('lip',.4,.035,.012,.03,.085,M['alu2'],.006,be,(0,-.055,0))
arm=empty('arm',(0,0,0),(0,0,0),P); solid('arm',.3,.95,.05,-.125,-.088,M['alu2'],.008,arm,(0,.5,0))

bpy.ops.mesh.primitive_plane_add(size=90); d=bpy.context.object; dm=mat('desk',(.022,.021,.022),.3); d.data.materials.append(dm)
t=dm.node_tree; b=t.nodes['Principled BSDF']
co=t.nodes.new('ShaderNodeTexCoord')
def noise(scale,detail,vec=None):
    n=t.nodes.new('ShaderNodeTexNoise'); n.inputs['Scale'].default_value=scale; n.inputs['Detail'].default_value=detail; t.links.new((vec or co.outputs['Object']),n.inputs['Vector']); return n
far=t.nodes.new('ShaderNodeMapRange'); far.inputs['From Min'].default_value=3.5; far.inputs['From Max'].default_value=9; sx=t.nodes.new('ShaderNodeSeparateXYZ'); t.links.new(co.outputs['Object'],sx.inputs[0]); t.links.new(sx.outputs['Y'],far.inputs[0])
hold=t.nodes.new('ShaderNodeHoldout'); trans=t.nodes.new('ShaderNodeBsdfTransparent'); mixf=t.nodes.new('ShaderNodeMixShader'); t.links.new(far.outputs[0],mixf.inputs[0]); t.links.new(b.outputs[0],mixf.inputs[1]); t.links.new(trans.outputs[0],mixf.inputs[2]); t.links.new(mixf.outputs[0],t.nodes['Material Output'].inputs[0])
g=noise(.9,6); mr=t.nodes.new('ShaderNodeMapRange'); mr.inputs['From Min'].default_value=.3; mr.inputs['From Max'].default_value=.7; mr.inputs['To Min'].default_value=.25; mr.inputs['To Max'].default_value=.33; t.links.new(g.outputs[0],mr.inputs[0]); t.links.new(mr.outputs[0],b.inputs['Roughness'])
f=noise(95,3); bp=t.nodes.new('ShaderNodeBump'); bp.inputs['Strength'].default_value=.10; bp.inputs['Distance'].default_value=.01; t.links.new(f.outputs[0],bp.inputs['Height']); t.links.new(bp.outputs[0],b.inputs['Normal'])

cam=bpy.data.cameras.new('c'); C=bpy.data.objects.new('c',cam); S.collection.objects.link(C); S.camera=C; C.location=LAY['cam']
C.rotation_euler=(Vector(LAY['look'])-Vector(LAY['cam'])).to_track_quat('-Z','Y').to_euler(); cam.sensor_fit='VERTICAL'; cam.sensor_height=24; cam.lens=LAY['lens']; cam.clip_end=200
w=bpy.data.worlds.new('w'); S.world=w; w.use_nodes=True; W0=w.node_tree.nodes['Background']; W0.inputs[0].default_value=(.35,.45,.7,1)
bpy.context.view_layer.update()

def area(loc,look,sx,sy,power,color):
    l=bpy.data.lights.new('a','AREA'); l.shape='RECTANGLE'; l.size=sx; l.size_y=sy; l.energy=power; l.color=color
    o=bpy.data.objects.new('a',l); S.collection.objects.link(o); o.location=loc; o.rotation_euler=(Vector(look)-Vector(loc)).to_track_quat('-Z','Y').to_euler(); return o

def corners(o,w,h):
    m=o.matrix_world; return [tuple(m@Vector(p)) for p in ((-w/2,h/2,0),(w/2,h/2,0),(w/2,-h/2,0),(-w/2,-h/2,0))]
def pose(o,off=(0,0,0)):
    m=o.matrix_world; return m@Vector(off), m.to_quaternion()
PIC=(3,4)
phonePhotoW=PSW; phoneOff=(0,.13,.01); lapH=1.36; lapOff=(-.62,-.05,.012)
p0,q0=pose(PS,phoneOff); p1,q1=pose(LS,lapOff)
camq=C.matrix_world.to_quaternion() @ Euler((-.10,.26,-.13)).to_quaternion()
mid=dict(wide=((-.35,-2.6,1.7),1.5),tall=((.05,-3.6,2.25),1.4))[LAYOUT]
def path(t):
    """Picture centre, orientation and width at 0..1 between the two screens."""
    e=t*t*(3-2*t); m=Vector(mid[0]); u=1-e
    ctrl=m*2-(p0+p1)/2
    pos=p0*u*u+ctrl*2*u*e+p1*e*e
    qm=camq.copy(); q=q0.slerp(qm,min(1,e*2)) if e<.5 else qm.slerp(q1,(e-.5)*2)
    w0,w1,wm=phonePhotoW,lapH*.75,mid[1]; bell=math.sin(math.pi*e); wid=(w0*u+w1*e)*(1-bell)+wm*bell
    return pos,q,wid
info=dict(layout=LAYOUT,fovY=math.degrees(cam.angle_y),aspect=W/H,camera=[list(r) for r in C.matrix_world],phone=corners(PS,PSW,PSH),laptop=corners(LS,SW,SH),
 phoneSize=(PSW,PSH),laptopSize=(SW,SH),phoneMatrix=[list(r) for r in PS.matrix_world],laptopMatrix=[list(r) for r in LS.matrix_world],phonePicture=dict(offset=phoneOff,width=phonePhotoW),laptopPicture=dict(offset=lapOff,height=lapH),mid=mid,overTurn=[camq.x,camq.y,camq.z,camq.w])
json.dump(info,open(os.path.join(HERE,'info-%s.json'%LAYOUT),'w'),indent=1)

def shot(path_): S.render.filepath=path_; bpy.ops.render.render(write_still=True)
if 'base' in WHAT:
    W0.inputs[1].default_value=.02
    r=[area((-3.5,6.5,4.6),(0,.4,.6),6,1.4,420,(.62,.74,1)),area((5.5,3.2,3.6),(1,.6,.6),.8,3,150,(.8,.86,1)),area((-6,-1.5,3.2),(-1.5,-.4,.8),.6,2.6,120,(.7,.8,1)),area((.6,1.2,6.5),(.8,.6,0),4,4,60,(.75,.83,1))]
    shot(OUT+'-base.png')
    for o in r: bpy.data.objects.remove(o)
if 'light' in WHAT:
    W0.inputs[1].default_value=0
    img=bpy.data.images.load(os.path.join(HERE,'evening.png')); me=bpy.data.meshes.new('pic'); me.from_pydata([(-.5,-2/3,0),(.5,-2/3,0),(.5,2/3,0),(-.5,2/3,0)],[],[(0,1,2,3)]); uv=me.uv_layers.new()
    for i,c in enumerate(((0,0),(1,0),(1,1),(0,1))): uv.data[i].uv=c
    pm=bpy.data.materials.new('pic'); pm.use_nodes=True; pt=pm.node_tree; pt.nodes.clear(); tx=pt.nodes.new('ShaderNodeTexImage'); tx.image=img; em=pt.nodes.new('ShaderNodeEmission'); hs=pt.nodes.new('ShaderNodeHueSaturation'); hs.inputs['Saturation'].default_value=1.55; o_=pt.nodes.new('ShaderNodeOutputMaterial'); pt.links.new(tx.outputs[0],hs.inputs['Color']); pt.links.new(hs.outputs[0],em.inputs[0]); pt.links.new(em.outputs[0],o_.inputs[0]); me.materials.append(pm)
    pic=bpy.data.objects.new('pic',me); S.collection.objects.link(pic); pic.visible_camera=False; pic.rotation_mode='QUATERNION'
    n=int(a[6]); only=[int(x) for x in a[7].split(',')] if len(a)>7 else range(n)
    for i in only:
        pos,q,wd=path(i/(n-1)); pic.location=pos; pic.rotation_quaternion=q; pic.scale=(wd,wd,wd); em.inputs[1].default_value=40*(.75/wd)**1.1*(1+3*math.sin(math.pi*i/(n-1))); M['glass'].node_tree.nodes['Principled BSDF'].inputs['Specular IOR Level'].default_value=0 if i in (0,n-1) else .22
        shot(OUT+'-light%d.png'%i)
