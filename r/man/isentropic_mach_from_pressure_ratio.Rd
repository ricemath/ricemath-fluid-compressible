% Made by r/tools/generate.py. Do not edit.
\name{isentropic_mach_from_pressure_ratio}
\alias{isentropic_mach_from_pressure_ratio}
\alias{isentropic_mach_from_pressure_ratio_f32}
\title{isentropic mach from pressure ratio}
\description{Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.}
\usage{
isentropic_mach_from_pressure_ratio(gamma, ratio)
isentropic_mach_from_pressure_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.}
}
\value{The Mach number (no unit), at least 0.}
