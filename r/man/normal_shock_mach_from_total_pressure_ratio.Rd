% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_mach_from_total_pressure_ratio}
\alias{normal_shock_mach_from_total_pressure_ratio}
\alias{normal_shock_mach_from_total_pressure_ratio_f32}
\title{normal shock mach from total pressure ratio}
\description{Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.}
\usage{
normal_shock_mach_from_total_pressure_ratio(gamma, ratio)
normal_shock_mach_from_total_pressure_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.}
}
\value{The Mach number before the shock (no unit), at least 1.}
