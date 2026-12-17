% Made by r/tools/generate.py. Do not edit.
\name{rayleigh_mach_from_total_temperature_ratio}
\alias{rayleigh_mach_from_total_temperature_ratio}
\alias{rayleigh_mach_from_total_temperature_ratio_f32}
\title{rayleigh mach from total temperature ratio}
\description{Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.}
\usage{
rayleigh_mach_from_total_temperature_ratio(gamma, ratio, regime)
rayleigh_mach_from_total_temperature_ratio_f32(gamma, ratio, regime)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.}
\item{regime}{("subsonic" or "supersonic"): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.}
}
\value{The Mach number (no unit) on the branch that you chose.}
