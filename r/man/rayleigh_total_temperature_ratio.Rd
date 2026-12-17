% Made by r/tools/generate.py. Do not edit.
\name{rayleigh_total_temperature_ratio}
\alias{rayleigh_total_temperature_ratio}
\alias{rayleigh_total_temperature_ratio_f32}
\title{rayleigh total temperature ratio}
\description{Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.}
\usage{
rayleigh_total_temperature_ratio(gamma, mach)
rayleigh_total_temperature_ratio_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 0.}
}
\value{The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit).}
