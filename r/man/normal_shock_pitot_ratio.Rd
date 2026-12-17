% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_pitot_ratio}
\alias{normal_shock_pitot_ratio}
\alias{normal_shock_pitot_ratio_f32}
\title{normal shock pitot ratio}
\description{Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.}
\usage{
normal_shock_pitot_ratio(gamma, mach)
normal_shock_pitot_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.}
}
\value{The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit).}
