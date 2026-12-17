% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_deflection}
\alias{oblique_shock_deflection}
\alias{oblique_shock_deflection_f32}
\title{oblique shock deflection}
\description{Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.}
\usage{
oblique_shock_deflection(gamma, mach, beta)
oblique_shock_deflection_f32(gamma, mach, beta)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
\item{beta}{(radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.}
}
\value{The flow turning angle (radian).}
