from dataclasses import dataclass, field
from enum import Enum, auto

class S(Enum): GROUND=auto(); AIR=auto(); LEDGE=auto(); OFFSTAGE=auto()
class M(Enum): DAIR=auto(); NAIR=auto(); UAIR=auto(); ZAIR=auto(); UPB=auto(); BAIR=auto(); CYCLONE=auto()
class C(Enum): NONE=auto(); GRAB=auto(); DTHROW=auto(); UTHROW=auto(); BROKEN=auto(); STOCK=auto()
@dataclass
class Snap:
    frame:int=0; lp:float=0; op:float=0; dist:float=7; dx:float=2; ly:float=0; oy:float=0
    ls:S=S.GROUND; os:S=S.GROUND; lvy:float=0; l_hit:bool=False; o_hit:bool=False; knocked:bool=False
    threat:bool=False; ledge:bool=False; lstocks:int=3; ostocks:int=3; center_delta:float=0
    confirm:object=C.NONE; jump_habit:bool=False; shield_habit:bool=False; roll_habit:bool=False; getup_habit:bool=False

class Brain:
    def __init__(self, stocks=3):
        self.combo=None; self.step=None; self.deadline=0; self.laststocks=stocks; self.taunt_at=None
        self.jump=[0,0]; self.shield=[0,0]; self.roll=[0,0]; self.getup=[0,0]; self.last_dodge=-999
    def obs(self,pair,v): pair[0]+=1; pair[1]+=bool(v)
    def strong(self,p): return p[0]>=8 and p[1]/p[0]>=.55
    def tick(self,s):
        self.obs(self.jump,s.jump_habit); self.obs(self.shield,s.shield_habit); self.obs(self.roll,s.roll_habit); self.obs(self.getup,s.getup_habit)
        if s.ostocks<self.laststocks: self.laststocks=s.ostocks; self.taunt_at=s.frame+20
        if s.confirm==C.GRAB:
            if s.op<=22: self.combo='ztd'
            elif s.op<=60: self.combo='low'
            elif s.op<=100: self.combo='mid'
            else: self.combo='high' if abs(s.dx)>20 else 'upthrow'
            self.step='throw'; self.deadline=s.frame+24
            return 'ThrowDown' if self.combo!='upthrow' else 'ThrowUp'
        if self.combo:
            if s.confirm==C.BROKEN or s.frame>self.deadline:
                self.combo=self.step=None; return 'AbortToAdvantage'
            if self.combo=='ztd':
                if self.step=='throw' and s.confirm==C.DTHROW: self.step='dair1'; self.deadline=s.frame+20; return 'ShortHopDair'
                if self.step=='dair1' and s.confirm==M.DAIR: self.step='nair'; self.deadline=s.frame+18; return 'FastFallNair'
                if self.step=='nair' and s.confirm==M.NAIR: self.step='dair2'; self.deadline=s.frame+18; return 'ShortHopDair'
                if self.step=='dair2' and s.confirm==M.DAIR: self.step='link'; self.deadline=s.frame+18; return 'FallingZair' if abs(s.dx)>3.4 else 'FallingUpAir'
                if self.step=='link' and s.confirm in (M.UAIR,M.ZAIR): self.step='upb'; self.deadline=s.frame+20; return 'DashUpB'
                if self.step=='upb' and s.confirm==M.UPB: self.combo=self.step=None; return 'Complete'
            return 'WaitForRealConfirm'
        if self.taunt_at is not None:
            if s.frame>=self.taunt_at and s.ls==S.GROUND and not s.l_hit: self.taunt_at=None; return 'Taunt'
            return 'TakeCenter'
        if s.l_hit or s.ls==S.OFFSTAGE: return 'Recover' if s.ls==S.OFFSTAGE else 'Stabilize'
        if s.ledge: return 'LedgeTrapDownTilt'
        if s.o_hit or s.knocked: return 'UpAir' if s.oy>s.ly+6 else 'TechChaseWait'
        if self.strong(self.jump) and s.dist<8: return 'UpAir'
        if self.strong(self.shield) and s.dist<4.5: return 'Grab'
        if s.ls==S.AIR:
            if s.threat and s.dist<4.5 and s.frame-self.last_dodge>60: self.last_dodge=s.frame; return 'AirDodge'
            return 'FastFallToStage' if s.lvy<=0 else 'DriftToStage'
        if s.dist<=3.5: return 'Shield' if s.threat else 'Grab'
        if s.dist<=8.5: return 'ShortHopZairFastFall'
        if s.dist>11: return 'TakeCenter' if abs(s.center_delta)>8 else 'Fireball'
        return 'DownTilt'

def tests():
    b=Brain()
    assert b.tick(Snap(dist=7))=='ShortHopZairFastFall'
    assert b.tick(Snap(frame=1,dist=14,center_delta=0))=='Fireball'
    assert b.tick(Snap(frame=2,confirm=C.GRAB,op=0))=='ThrowDown'
    assert b.tick(Snap(frame=4,confirm=C.DTHROW,op=3))=='ShortHopDair'
    assert b.tick(Snap(frame=10,confirm=M.DAIR,op=8))=='FastFallNair'
    assert b.tick(Snap(frame=15,confirm=M.NAIR,op=12))=='ShortHopDair'
    assert b.tick(Snap(frame=20,confirm=M.DAIR,op=18,dx=2))=='FallingUpAir'
    assert b.tick(Snap(frame=25,confirm=M.UAIR,op=25))=='DashUpB'
    assert b.tick(Snap(frame=30,confirm=M.UPB,op=70))=='Complete'
    b2=Brain(); b2.tick(Snap(confirm=C.GRAB,op=0)); assert b2.tick(Snap(frame=30,confirm=C.NONE))=='AbortToAdvantage'
    b3=Brain(); assert b3.tick(Snap(frame=100,ls=S.AIR,lvy=-1,dist=7))=='FastFallToStage'
    b4=Brain(); assert b4.tick(Snap(frame=10,ostocks=2))=='TakeCenter'; assert b4.tick(Snap(frame=30,ostocks=2))=='Taunt'
    b5=Brain()
    for i in range(8): b5.tick(Snap(frame=i,dist=12,jump_habit=True))
    assert b5.tick(Snap(frame=20,dist=6))=='UpAir'
    print('GOD LUIGI v2 host tests: PASS')

if __name__=='__main__': tests()
