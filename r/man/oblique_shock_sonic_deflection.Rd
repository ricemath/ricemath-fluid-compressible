% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_sonic_deflection}
\alias{oblique_shock_sonic_deflection}
\alias{oblique_shock_sonic_deflection_f32}
\title{oblique shock sonic deflection}
\description{Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.}
\usage{
oblique_shock_sonic_deflection(gamma, mach)
oblique_shock_sonic_deflection_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
}
\value{The turning angle (radian) at which the Mach number after the shock is 1.}
