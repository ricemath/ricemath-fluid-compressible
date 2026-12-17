% Made by r/tools/generate.py. Do not edit.
\name{rayleigh_mach_from_pressure_ratio}
\alias{rayleigh_mach_from_pressure_ratio}
\alias{rayleigh_mach_from_pressure_ratio_f32}
\title{rayleigh mach from pressure ratio}
\description{Tells you the Mach number when you know the pressure compared with its value at Mach 1.}
\usage{
rayleigh_mach_from_pressure_ratio(gamma, ratio)
rayleigh_mach_from_pressure_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.}
}
\value{The Mach number (no unit).}
