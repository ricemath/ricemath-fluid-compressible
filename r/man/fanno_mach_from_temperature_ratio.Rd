% Made by r/tools/generate.py. Do not edit.
\name{fanno_mach_from_temperature_ratio}
\alias{fanno_mach_from_temperature_ratio}
\alias{fanno_mach_from_temperature_ratio_f32}
\title{fanno mach from temperature ratio}
\description{Tells you the Mach number when you know the temperature compared with its value at Mach 1.}
\usage{
fanno_mach_from_temperature_ratio(gamma, ratio)
fanno_mach_from_temperature_ratio_f32(gamma, ratio)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{ratio}{(no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.}
}
\value{The Mach number (no unit).}
