% Made by r/tools/generate.py. Do not edit.
\name{isentropic_mach_from_temperature_ratio}
\alias{isentropic_mach_from_temperature_ratio}
\alias{isentropic_mach_from_temperature_ratio_f32}
\title{isentropic mach from temperature ratio}
\description{Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.}
\usage{
isentropic_mach_from_temperature_ratio(gamma, ratio)
isentropic_mach_from_temperature_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.}
}
\value{The Mach number (no unit), at least 0.}
