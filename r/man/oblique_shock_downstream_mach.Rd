% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_downstream_mach}
\alias{oblique_shock_downstream_mach}
\alias{oblique_shock_downstream_mach_f32}
\title{oblique shock downstream mach}
\description{Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.}
\usage{
oblique_shock_downstream_mach(gamma, mach, beta)
oblique_shock_downstream_mach_f32(gamma, mach, beta)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
\item{beta}{(radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.}
}
\value{The Mach number after the shock (no unit).}
