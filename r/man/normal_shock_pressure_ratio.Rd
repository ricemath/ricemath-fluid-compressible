% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_pressure_ratio}
\alias{normal_shock_pressure_ratio}
\alias{normal_shock_pressure_ratio_f32}
\title{normal shock pressure ratio}
\description{Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.}
\usage{
normal_shock_pressure_ratio(gamma, mach)
normal_shock_pressure_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.}
}
\value{The ratio p2/p1, the pressure after the shock over the pressure before it (no unit).}
