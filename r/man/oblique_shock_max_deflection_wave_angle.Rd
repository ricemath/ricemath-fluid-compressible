% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_max_deflection_wave_angle}
\alias{oblique_shock_max_deflection_wave_angle}
\alias{oblique_shock_max_deflection_wave_angle_f32}
\title{oblique shock max deflection wave angle}
\description{Tells you the angle of the shock when the turn is the largest one possible.}
\usage{
oblique_shock_max_deflection_wave_angle(gamma, mach)
oblique_shock_max_deflection_wave_angle_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
}
\value{The shock angle (radian) at the largest turn.}
