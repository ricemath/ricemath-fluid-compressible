"""50-digit Taylor-Maccoll event-cell seam measurements, derived from src/conical.rs.

Uses independent mpmath arithmetic. No crate call and no external gas data.
The event index is fixed while locating a boundary; one-sided evaluations then
use the cells immediately before and after that boundary.
"""
import mpmath as mp


def cone_seams():
    """Return table rows at a representative event boundary for each precision grid."""
    g, m = mp.mpf("1.4"), mp.mpf(2)
    a = (g-1)/2

    def shock(beta):
        s, c = mp.sin(beta), mp.cos(beta)
        mn = m*s
        rho = (g+1)*mn*mn/(2+(g-1)*mn*mn)
        pressure = 1+2*g/(g+1)*(mn*mn-1)
        turn = mp.atan2(2*c*(mn*mn-1), s*(m*m*(g+mp.cos(2*beta))+2))
        behind = mp.sqrt((1+(g-1)*mn*mn/2)/(g*mn*mn-(g-1)/2))/mp.sin(beta-turn)
        speed = mp.sqrt(1/(1+1/(a*behind*behind)))
        return (speed*mp.cos(beta-turn), -speed*mp.sin(beta-turn)), behind, pressure

    def slope(t, v):
        vr, vt = v
        c = a*(1-vr*vr-vt*vt)
        return vt, (vt*vt*vr-c*(2*vr+vt/mp.tan(t)))/(c-vt*vt)

    def step(t, v, h):
        d = -h
        k1 = slope(t,v)
        k2 = slope(t+d/2,tuple(x+d*y/2 for x,y in zip(v,k1)))
        k3 = slope(t+d/2,tuple(x+d*y/2 for x,y in zip(v,k2)))
        k4 = slope(t+d,tuple(x+d*y for x,y in zip(v,k3)))
        return tuple(x+d*(p+2*q+2*r+s)/6 for x,p,q,r,s in zip(v,k1,k2,k3,k4))

    def state(beta, count, index):
        v, _, _ = shock(beta)
        h=beta/count
        for j in range(index):
            v=step(beta-j*h,v,h)
        return beta-index*h,v

    def output(beta,count,index):
        t,v=state(beta,count,index)
        h=beta/count
        tau=mp.findroot(lambda d: step(t,v,d)[1], (mp.mpf(0),h), solver="secant")
        vr=step(t,v,tau)[0]
        surface=mp.sqrt(vr*vr/(a*(1-vr*vr)))
        _,behind,pressure=shock(beta)
        rise=((1+a*behind*behind)/(1+a*surface*surface))**(g/(g-1))
        return t-tau,surface,pressure*rise

    rows=[]
    for count in (500,4000):
        beta=mp.mpf("0.7")
        v,_,_=shock(beta)
        h=beta/count
        for j in range(1,count):
            v=step(beta-(j-1)*h,v,h)
            if v[1]>=0:
                break
        boundary=mp.findroot(lambda b: state(b,count,j)[1][1],(beta,beta+mp.mpf("0.00001")),
                             solver="secant",tol=mp.mpf("1e-42"))
        base=output(boundary,count,j-1)
        delta=mp.mpf("1e-14")
        lower=output(boundary-delta,count,j-1)
        upper=output(boundary+delta,count,j)
        # The crossing direction is verified from the sign at the fixed cell edge.
        if state(boundary-delta,count,j)[1][1] < 0:
            lower=output(boundary-delta,count,j)
            upper=output(boundary+delta,count,j-1)
        for field,y,l,r in zip(("cone_angle","surface_mach","surface_pressure_ratio"),base,lower,upper):
            fmt=lambda x:mp.nstr(x,12)
            rows.append(f"| C{count}-{field} | beta = {fmt(boundary)} (cell {j}) | 0 (shared cell state) | {fmt((y-l)/delta)} | {fmt((r-y)/delta)} | corner |")
    return rows
