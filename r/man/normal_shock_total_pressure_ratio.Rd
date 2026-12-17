% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_total_pressure_ratio}
\alias{normal_shock_total_pressure_ratio}
\alias{normal_shock_total_pressure_ratio_f32}
\title{normal shock total pressure ratio}
\description{Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.}
\usage{
normal_shock_total_pressure_ratio(gamma, mach)
normal_shock_total_pressure_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.}
}
\value{The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit).}
