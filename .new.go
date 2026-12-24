// smoothTerms holds the shared sub-expressions of the gradients.
type smoothTerms struct {
	v, g, m, t, tg, tm, c, gm1, gp1, r, dr float64
}

func newSmoothTerms(v, g, m float64) smoothTerms {
	return smoothTerms{
		v: v, g: g, m: m,
		t: 1 + (g-1)*m*m*0.5, tg: m * m * 0.5, tm: (g - 1) * m,
		c: g*0.5 + 0.5, gm1: g - 1, gp1: g + 1,
		r: 1 / (m * m), dr: -2 / (m * m * m),
	}
}

func gradIsenT(s smoothTerms) [2]float64 { return [2]float64{s.tg, s.tm} }

func gradIsenP(s smoothTerms) [2]float64 {
	a, da := s.g/s.gm1, -1/(s.gm1*s.gm1)
	return [2]float64{s.v * (da*math.Log(s.t) + a*s.tg/s.t), s.v * a * s.tm / s.t}
}

func gradIsenRho(s smoothTerms) [2]float64 {
	a, da := 1/s.gm1, -1/(s.gm1*s.gm1)
	return [2]float64{s.v * (da*math.Log(s.t) + a*s.tg/s.t), s.v * a * s.tm / s.t}
}

func gradIsenA(s smoothTerms) [2]float64 {
	m, gm1, gp1 := s.m, s.gm1, s.gp1
	d := gm1 * (m*m - 1) / gp1
	e := gp1 / (gm1 * 2)
	l := math.Log1p(d)
	return [2]float64{s.v * (-1/(gm1*gm1)*l + e*(m*m-1)*2/(gp1*gp1)/(1+d)), s.v * (e*2*gm1*m/gp1/(1+d) - 1/m)}
}

func gradFannoT(s smoothTerms) [2]float64 {
	return [2]float64{0.5/s.t - s.c*(s.m*s.m*0.5)/(s.t*s.t), -s.c * s.tm / (s.t * s.t)}
}

func gradFannoP(s smoothTerms) [2]float64 {
	return [2]float64{s.v * 0.5 * (0.5/s.c - s.m*s.m*0.5/s.t), s.v * (-0.5*s.tm/s.t - 1/s.m)}
}

func gradFannoRho(s smoothTerms) [2]float64 {
	return [2]float64{s.v * (0.25*s.m*s.m/s.t - 0.25/s.c), s.v * (0.5*s.tm/s.t - 1/s.m)}
}

func gradFannoV(s smoothTerms) [2]float64 {
	return [2]float64{s.v * (0.25/s.c - 0.25*s.m*s.m/s.t), math.Sqrt(s.c) / (s.t * math.Sqrt(s.t))}
}

func gradNsM(s smoothTerms) [2]float64 {
	n, dn := 2*s.r+s.gm1, 2*s.dr
	den := 2*s.g - s.gm1*s.r
	k := 1 / (2 * math.Sqrt(n/den))
	return [2]float64{k * (den - n*(2-s.r)) / (den * den), k * (dn*den + n*s.gm1*s.dr) / (den * den)}
}

func gradNsP(s smoothTerms) [2]float64 {
	return [2]float64{2 * (s.m*s.m - 1) / (s.gp1 * s.gp1), 4 * s.g * s.m / s.gp1}
}

func gradNsRho(s smoothTerms) [2]float64 {
	den := s.gm1 + 2*s.r
	return [2]float64{(2*s.r - 2) / (den * den), -s.gp1 * 2 * s.dr / (den * den)}
}

func gradNsT(s smoothTerms) [2]float64 {
	w := s.m*s.m - 1
	p := 1 + 2*s.g/s.gp1*w
	den := s.gm1 + 2*s.r
	rho := s.gp1 / den
	dpg, dpm := 2*w/(s.gp1*s.gp1), 4*s.g*s.m/s.gp1
	drg, drm := (2*s.r-2)/(den*den), -s.gp1*2*s.dr/(den*den)
	return [2]float64{(dpg*rho - p*drg) / (rho * rho), (dpm*rho - p*drm) / (rho * rho)}
}

func gradRayP(s smoothTerms) [2]float64 {
	den := 1 + s.g*s.m*s.m
	return [2]float64{1/den - s.gp1*s.m*s.m/(den*den), -s.gp1 * 2 * s.g * s.m / (den * den)}
}

func gradRayRho(s smoothTerms) [2]float64 {
	return [2]float64{(1 - s.r) / (s.gp1 * s.gp1), s.dr / s.gp1}
}

func gradRayV(s smoothTerms) [2]float64 {
	if s.m == 0 {
		return [2]float64{}
	}
	den := s.r + s.g
	return [2]float64{(s.r - 1) / (den * den), -s.gp1 * s.dr / (den * den)}
}

// smoothGradients maps each kind to its gradient.
var smoothGradients = [...]func(smoothTerms) [2]float64{
	kIsenT: gradIsenT, kIsenP: gradIsenP, kIsenRho: gradIsenRho, kIsenA: gradIsenA,
	kFannoT: gradFannoT, kFannoP: gradFannoP, kFannoRho: gradFannoRho, kFannoV: gradFannoV,
	kNsM: gradNsM, kNsP: gradNsP, kNsRho: gradNsRho, kNsT: gradNsT,
	kRayP: gradRayP, kRayRho: gradRayRho, kRayV: gradRayV,
}

// smoothGradient returns [d/dgamma, d/dmach] of function k with plain value v.
func smoothGradient(k smoothKind, v, g, m float64) [2]float64 {
	return smoothGradients[k](newSmoothTerms(v, g, m))
}

// smoothMachLimit is the lower limit of mach of function k.
func smoothMachLimit(k smoothKind) Limit {
	if k == kIsenA || k == kFannoP || k == kFannoRho || k == kRayRho {
		return Limit{Lo: 0, HasLo: true, LoOpen: true}
	}
	if k >= kNsM && k <= kNsT {
		return Limit{Lo: 1, HasLo: true}
	}
	return Limit{Lo: 0, HasLo: true}
}

