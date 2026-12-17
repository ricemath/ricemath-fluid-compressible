% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_mach_from_pressure_ratio}
\alias{normal_shock_mach_from_pressure_ratio}
\alias{normal_shock_mach_from_pressure_ratio_f32}
\title{normal shock mach from pressure ratio}
\description{Tells you how fast the flow was before a straight shock, when you know the pressure jump.}
\usage{
normal_shock_mach_from_pressure_ratio(gamma, ratio)
normal_shock_mach_from_pressure_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.}
}
\value{The Mach number before the shock (no unit), at least 1.}
