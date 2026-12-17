% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_wave_angle}
\alias{oblique_shock_wave_angle}
\alias{oblique_shock_wave_angle_f32}
\title{oblique shock wave angle}
\description{Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.}
\usage{
oblique_shock_wave_angle(gamma, mach, theta, branch)
oblique_shock_wave_angle_f32(gamma, mach, theta, branch)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
\item{theta}{(radian): the angle by which the flow turns. It is finite and at least 0.}
\item{branch}{("weak" or "strong"): which of the two possible shocks you want. The weak shock is the usual one.}
}
\value{The shock angle (radian) of the branch that you chose.}
